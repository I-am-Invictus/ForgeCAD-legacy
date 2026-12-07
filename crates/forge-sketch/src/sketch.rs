//! The [`Sketch`] aggregate: entities + constraints on a reference plane,
//! with validation, cascade deletion, and solving.
//!
//! A sketch is a **history object** (`PHASE_2.md` §2.2): it is stored in
//! the Part Studio's feature history (as a `FeatureKind::Sketch` in
//! `forge-doc`) and its solved geometry is what Phase 3 features consume.
//! The sketch stores its *definition* (entities at their current, solved
//! coordinates + constraints); re-solving is deterministic, so the solved
//! geometry is reproducible from the definition alone (ADR-0004: geometry
//! is derived, never stored separately).

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::constraints::{validate_point_ref, Constraint, ConstraintKind};
use crate::error::SketchError;
use crate::geometry::{Entity, EntityKind, PointRef};
use crate::id::{ConstraintId, EntityId, SketchId};
use crate::plane::SketchPlane;
use crate::solver::{self, SolveReport, SolverOptions};

/// A parametric 2D sketch: geometry entities + constraints on a reference
/// plane.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Sketch {
    /// Stable identifier; never reused or renumbered.
    pub id: SketchId,
    /// The reference plane the sketch is drawn on.
    pub plane: SketchPlane,
    /// Sketch entities, in creation order. Coordinates are the *current*
    /// (solved) values: the solver moves them in place.
    pub entities: Vec<Entity>,
    /// Constraints, in creation order.
    pub constraints: Vec<Constraint>,
}

impl Sketch {
    /// Creates an empty sketch on the given plane.
    pub fn new(plane: SketchPlane) -> Self {
        Self {
            id: SketchId::new(),
            plane,
            entities: Vec::new(),
            constraints: Vec::new(),
        }
    }

    /// Looks up an entity by ID.
    pub fn entity(&self, id: EntityId) -> Option<&Entity> {
        self.entities.iter().find(|e| e.id == id)
    }

    /// Mutable lookup of an entity by ID.
    pub fn entity_mut(&mut self, id: EntityId) -> Option<&mut Entity> {
        self.entities.iter_mut().find(|e| e.id == id)
    }

    /// Looks up a constraint by ID.
    pub fn constraint(&self, id: ConstraintId) -> Option<&Constraint> {
        self.constraints.iter().find(|c| c.id == id)
    }

    /// Appends an entity. Validates its parameters and rejects duplicate
    /// IDs; on error the sketch is left untouched (atomic).
    pub fn add_entity(&mut self, entity: Entity) -> Result<(), SketchError> {
        entity.validate()?;
        if self.entity(entity.id).is_some() {
            return Err(SketchError::invalid_input(format!(
                "duplicate entity ID {}",
                entity.id
            )));
        }
        self.entities.push(entity);
        Ok(())
    }

    /// Removes an entity and **every constraint referencing it** (cascade).
    /// Unrelated entities and constraints are untouched. Errors if the ID
    /// is unknown.
    pub fn remove_entity(&mut self, id: EntityId) -> Result<(), SketchError> {
        let idx = self
            .entities
            .iter()
            .position(|e| e.id == id)
            .ok_or_else(|| SketchError::invalid_reference(format!("unknown entity {id}")))?;
        self.entities.remove(idx);
        self.constraints
            .retain(|c| !c.kind.referenced_entities().contains(&id));
        Ok(())
    }

    /// Appends a constraint after full validation:
    ///
    /// 1. every referenced entity exists,
    /// 2. every [`PointRef`] resolves against its entity kind,
    /// 3. the constraint is semantically valid for the referenced kinds
    ///    (type compatibility, sane dimensional values),
    /// 4. no duplicate `Fixed` on the same entity.
    ///
    /// On error the sketch is left untouched (atomic).
    pub fn add_constraint(&mut self, constraint: Constraint) -> Result<(), SketchError> {
        if self.constraint(constraint.id).is_some() {
            return Err(SketchError::invalid_input(format!(
                "duplicate constraint ID {}",
                constraint.id
            )));
        }
        let kind_of = |id: EntityId| self.entity(id).map(|e| e.kind);
        for id in constraint.kind.referenced_entities() {
            if self.entity(id).is_none() {
                return Err(SketchError::invalid_reference(format!(
                    "constraint references unknown entity {id}"
                )));
            }
        }
        self.validate_point_refs(&constraint.kind, &kind_of)?;
        constraint.kind.validate_semantics(&kind_of)?;
        if let ConstraintKind::Fixed { entity } = &constraint.kind {
            if self.is_grounded(*entity) {
                return Err(SketchError::invalid_constraint(format!(
                    "entity {entity} is already grounded"
                )));
            }
        }
        self.constraints.push(constraint);
        Ok(())
    }

    /// Removes a constraint. Unrelated constraints are untouched. Errors
    /// if the ID is unknown.
    pub fn remove_constraint(&mut self, id: ConstraintId) -> Result<(), SketchError> {
        let idx = self
            .constraints
            .iter()
            .position(|c| c.id == id)
            .ok_or_else(|| SketchError::invalid_reference(format!("unknown constraint {id}")))?;
        self.constraints.remove(idx);
        Ok(())
    }

    /// Updates a dimensional constraint's value (the sketch's editable
    /// parameter). Errors if the constraint is unknown or not
    /// dimensional.
    pub fn set_dimension_value(&mut self, id: ConstraintId, value: f64) -> Result<(), SketchError> {
        if !value.is_finite() {
            return Err(SketchError::invalid_input(format!(
                "dimensional value must be finite, got {value}"
            )));
        }
        let constraint = self
            .constraint(id)
            .ok_or_else(|| SketchError::invalid_reference(format!("unknown constraint {id}")))?
            .clone();
        let mut kind = constraint.kind;
        match &mut kind {
            ConstraintKind::Distance { value: v, .. }
            | ConstraintKind::DistancePointLine { value: v, .. }
            | ConstraintKind::DistanceX { value: v, .. }
            | ConstraintKind::DistanceY { value: v, .. }
            | ConstraintKind::Radius { value: v, .. }
            | ConstraintKind::Diameter { value: v, .. }
            | ConstraintKind::Angle { value: v, .. } => *v = value,
            _ => {
                return Err(SketchError::invalid_constraint(format!(
                    "constraint {id} is not dimensional"
                )))
            }
        }
        // Re-validate the new value against the constraint's rules.
        let kind_of = |eid: EntityId| self.entity(eid).map(|e| e.kind);
        kind.validate_semantics(&kind_of)?;
        if let Some(c) = self.constraints.iter_mut().find(|c| c.id == id) {
            c.kind = kind;
        }
        Ok(())
    }

    /// The set of entities grounded by a `Fixed` constraint.
    pub fn grounded_entities(&self) -> HashSet<EntityId> {
        self.constraints
            .iter()
            .filter_map(|c| match &c.kind {
                ConstraintKind::Fixed { entity } => Some(*entity),
                _ => None,
            })
            .collect()
    }

    /// Whether an entity is grounded.
    pub fn is_grounded(&self, id: EntityId) -> bool {
        self.grounded_entities().contains(&id)
    }

    /// Full validation: every entity's parameters are valid, every
    /// constraint resolves and is semantically valid, no duplicate
    /// `Fixed`, and no duplicate entity/constraint IDs.
    pub fn validate(&self) -> Result<(), SketchError> {
        self.validate_structural()?;
        let mut seen_entities = HashSet::new();
        for entity in &self.entities {
            if !seen_entities.insert(entity.id) {
                return Err(SketchError::invalid_input(format!(
                    "duplicate entity ID {}",
                    entity.id
                )));
            }
            entity.validate()?;
        }
        let mut seen_constraints = HashSet::new();
        let kind_of = |id: EntityId| self.entity(id).map(|e| e.kind);
        for constraint in &self.constraints {
            if !seen_constraints.insert(constraint.id) {
                return Err(SketchError::invalid_input(format!(
                    "duplicate constraint ID {}",
                    constraint.id
                )));
            }
            for id in constraint.kind.referenced_entities() {
                if self.entity(id).is_none() {
                    return Err(SketchError::invalid_reference(format!(
                        "constraint {} references unknown entity {id}",
                        constraint.id
                    )));
                }
            }
            self.validate_point_refs(&constraint.kind, &kind_of)?;
            constraint.kind.validate_semantics(&kind_of)?;
            if let ConstraintKind::Fixed { entity } = &constraint.kind {
                let count = self
                    .constraints
                    .iter()
                    .filter(
                        |c| matches!(&c.kind, ConstraintKind::Fixed { entity: e } if e == entity),
                    )
                    .count();
                if count > 1 {
                    return Err(SketchError::invalid_constraint(format!(
                        "entity {entity} is grounded more than once"
                    )));
                }
            }
        }
        Ok(())
    }

    /// Structural validation used before solving: entity parameters valid,
    /// constraints resolve. (Duplicate-ID checks live in [`validate`];
    /// the add/remove APIs guarantee uniqueness incrementally.)
    pub fn validate_structural(&self) -> Result<(), SketchError> {
        for entity in &self.entities {
            entity.validate()?;
        }
        let kind_of = |id: EntityId| self.entity(id).map(|e| e.kind);
        for constraint in &self.constraints {
            for id in constraint.kind.referenced_entities() {
                if self.entity(id).is_none() {
                    return Err(SketchError::invalid_reference(format!(
                        "constraint {} references unknown entity {id}",
                        constraint.id
                    )));
                }
            }
            self.validate_point_refs(&constraint.kind, &kind_of)?;
        }
        Ok(())
    }

    /// Validates every [`PointRef`] in a constraint kind.
    fn validate_point_refs(
        &self,
        kind: &ConstraintKind,
        kind_of: &dyn Fn(EntityId) -> Option<EntityKind>,
    ) -> Result<(), SketchError> {
        let refs = point_refs_of(kind);
        for pr in refs {
            validate_point_ref(&pr, kind_of)?;
        }
        Ok(())
    }

    /// Solves the sketch in place with default options and returns the
    /// structured report.
    pub fn solve(&mut self) -> Result<SolveReport, SketchError> {
        self.solve_with(&SolverOptions::default())
    }

    /// Solves the sketch in place with explicit options.
    pub fn solve_with(&mut self, options: &SolverOptions) -> Result<SolveReport, SketchError> {
        solver::solve(self, options)
    }

    /// Moves an entity's parameters to `params` (in the entity's variable
    /// order) and re-solves. Grounded entities cannot be moved. This is
    /// the drag/edit entry point: the UI sets the dragged geometry and the
    /// solver restores consistency.
    pub fn move_entity(
        &mut self,
        id: EntityId,
        params: &[f64],
        options: &SolverOptions,
    ) -> Result<SolveReport, SketchError> {
        if self.is_grounded(id) {
            return Err(SketchError::invalid_input(format!(
                "entity {id} is grounded and cannot be moved"
            )));
        }
        {
            let entity = self
                .entity_mut(id)
                .ok_or_else(|| SketchError::invalid_reference(format!("unknown entity {id}")))?;
            if params.len() != entity.param_count() {
                return Err(SketchError::invalid_input(format!(
                    "entity {id} expects {} parameters, got {}",
                    entity.param_count(),
                    params.len()
                )));
            }
            if !params.iter().all(|v| v.is_finite()) {
                return Err(SketchError::invalid_input(
                    "entity parameters must be finite",
                ));
            }
            let next = entity.kind.read_params(params);
            // Validate the proposed geometry *before* committing it, so an
            // invalid drag never corrupts the sketch.
            let probe = Entity {
                id: entity.id,
                kind: next,
                construction: entity.construction,
            };
            probe.validate()?;
            entity.kind = next;
        }
        self.solve_with(options)
    }
}

/// Collects every [`PointRef`] appearing in a constraint kind.
fn point_refs_of(kind: &ConstraintKind) -> Vec<PointRef> {
    let mut out = Vec::new();
    match kind {
        ConstraintKind::Coincident { a, b } => {
            out.push(*a);
            out.push(*b);
        }
        ConstraintKind::Symmetric { p1, p2, .. } => {
            out.push(*p1);
            out.push(*p2);
        }
        ConstraintKind::Midpoint { point, .. } => out.push(*point),
        ConstraintKind::PointOnCurve { point, .. } => out.push(*point),
        ConstraintKind::Distance { a, b, .. }
        | ConstraintKind::DistanceX { a, b, .. }
        | ConstraintKind::DistanceY { a, b, .. } => {
            out.push(*a);
            out.push(*b);
        }
        ConstraintKind::DistancePointLine { point, .. } => out.push(*point),
        _ => {}
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line_entity(x1: f64, y1: f64, x2: f64, y2: f64) -> Entity {
        Entity::new(EntityKind::Line { x1, y1, x2, y2 }, false)
    }

    #[test]
    fn add_and_remove_entities() {
        let mut sketch = Sketch::new(SketchPlane::Top);
        let e = line_entity(0.0, 0.0, 10.0, 0.0);
        let id = e.id;
        sketch.add_entity(e).unwrap();
        assert_eq!(sketch.entities.len(), 1);
        assert!(sketch.entity(id).is_some());
        sketch.remove_entity(id).unwrap();
        assert!(sketch.entities.is_empty());
        assert!(sketch.remove_entity(id).is_err()); // already gone
    }

    #[test]
    fn removing_an_entity_cascades_to_its_constraints() {
        let mut sketch = Sketch::new(SketchPlane::Top);
        let a = line_entity(0.0, 0.0, 10.0, 0.0);
        let b = line_entity(0.0, 0.0, 0.0, 10.0);
        let (aid, bid) = (a.id, b.id);
        sketch.add_entity(a).unwrap();
        sketch.add_entity(b).unwrap();
        let c = Constraint::new(ConstraintKind::Perpendicular { a: aid, b: bid });
        let cid = c.id;
        sketch.add_constraint(c).unwrap();
        assert_eq!(sketch.constraints.len(), 1);
        sketch.remove_entity(aid).unwrap();
        assert!(sketch.constraints.is_empty()); // cascaded
        assert!(sketch.entity(bid).is_some()); // b untouched
        assert!(sketch.remove_constraint(cid).is_err());
    }

    #[test]
    fn invalid_entity_parameters_are_rejected_atomically() {
        let mut sketch = Sketch::new(SketchPlane::Top);
        let bad = Entity::new(
            EntityKind::Circle {
                cx: 0.0,
                cy: 0.0,
                r: -1.0,
            },
            false,
        );
        assert!(sketch.add_entity(bad).is_err());
        assert!(sketch.entities.is_empty());
    }

    #[test]
    fn constraints_reject_unknown_and_wrong_typed_entities() {
        let mut sketch = Sketch::new(SketchPlane::Top);
        let circle = Entity::new(
            EntityKind::Circle {
                cx: 0.0,
                cy: 0.0,
                r: 5.0,
            },
            false,
        );
        let cid = circle.id;
        sketch.add_entity(circle).unwrap();
        // Horizontal on a circle: invalid constraint.
        let c = Constraint::new(ConstraintKind::Horizontal { line: cid });
        assert!(sketch.add_constraint(c).is_err());
        // Unknown entity reference.
        let c = Constraint::new(ConstraintKind::Horizontal {
            line: EntityId::new(),
        });
        assert!(sketch.add_constraint(c).is_err());
        assert!(sketch.constraints.is_empty());
    }

    #[test]
    fn duplicate_fixed_is_rejected() {
        let mut sketch = Sketch::new(SketchPlane::Top);
        let e = line_entity(0.0, 0.0, 10.0, 0.0);
        let id = e.id;
        sketch.add_entity(e).unwrap();
        sketch
            .add_constraint(Constraint::new(ConstraintKind::Fixed { entity: id }))
            .unwrap();
        let dup = Constraint::new(ConstraintKind::Fixed { entity: id });
        assert!(sketch.add_constraint(dup).is_err());
    }

    #[test]
    fn grounded_entities_cannot_be_moved() {
        let mut sketch = Sketch::new(SketchPlane::Top);
        let e = line_entity(0.0, 0.0, 10.0, 0.0);
        let id = e.id;
        sketch.add_entity(e).unwrap();
        sketch
            .add_constraint(Constraint::new(ConstraintKind::Fixed { entity: id }))
            .unwrap();
        assert!(sketch.is_grounded(id));
        let err = sketch
            .move_entity(id, &[1.0, 1.0, 2.0, 2.0], &SolverOptions::default())
            .unwrap_err();
        assert_eq!(err.kind, crate::error::SketchErrorKind::InvalidInput);
    }

    #[test]
    fn move_entity_rejects_wrong_arity_and_non_finite() {
        let mut sketch = Sketch::new(SketchPlane::Top);
        let e = line_entity(0.0, 0.0, 10.0, 0.0);
        let id = e.id;
        sketch.add_entity(e).unwrap();
        assert!(sketch
            .move_entity(id, &[1.0, 2.0], &SolverOptions::default())
            .is_err()); // line needs 4
        assert!(sketch
            .move_entity(id, &[f64::NAN, 0.0, 1.0, 0.0], &SolverOptions::default())
            .is_err());
        // Sketch unchanged after rejected moves.
        assert_eq!(sketch.entity(id).unwrap().kind, {
            EntityKind::Line {
                x1: 0.0,
                y1: 0.0,
                x2: 10.0,
                y2: 0.0,
            }
        });
    }
}
