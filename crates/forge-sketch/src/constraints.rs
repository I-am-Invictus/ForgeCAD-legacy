//! Sketch constraints: geometric relations and dimensional parameters.
//!
//! Per `SKETCH_SOLVER.md` §3 and `PHASE_2.md` §2.1, the Phase 2
//! constraint set is:
//!
//! **Geometric** (target residual 0):
//! `Coincident`, `Horizontal`, `Vertical`, `Parallel`, `Perpendicular`,
//! `Tangent`, `Equal`, `Concentric`, `Symmetric`, `Midpoint`,
//! `PointOnCurve`, plus `Fixed` (grounding — removes an entity from the
//! solver's variable set).
//!
//! **Dimensional** (target residual `value`): `Distance` (point–point),
//! `DistancePointLine`, `DistanceX` / `DistanceY` (horizontal / vertical
//! distance), `Radius`, `Diameter`, `Angle`.
//!
//! Every constraint carries a stable [`ConstraintId`]. Dimensional values
//! are the sketch's named parameters: editing a value and re-solving
//! drives the geometry (Phase 3+ may reference them by name from
//! features; `PHASE_2.md` §6).
//!
//! Residual conventions (all lengths mm, angles radians):
//!
//! - `Tangent` uses the **squared** form `signed_dist² − r²`, which is
//!   smooth everywhere and captures tangency from either side of the
//!   line/circle pair. Circle–circle tangent is **external** tangency
//!   (`dist² − (r₁+r₂)²`); internal tangency is out of Phase 2 scope.
//! - Arc tangency/point-on-arc constrain the underlying circle; the
//!   angular extent is not enforced by the solver (UI-level concern).
//! - `Angle` residuals wrap to `(-π, π]`; any finite value is accepted
//!   and interpreted modulo 2π.

use serde::{Deserialize, Serialize};

use crate::geometry::{EntityKind, PointRef};
use crate::id::{ConstraintId, EntityId};

/// A constraint with a stable identifier.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Constraint {
    /// Stable identifier; never reused or renumbered.
    pub id: ConstraintId,
    /// The constraint relation and its operands/value.
    pub kind: ConstraintKind,
}

impl Constraint {
    /// Creates a constraint with a fresh identifier.
    pub fn new(kind: ConstraintKind) -> Self {
        Self {
            id: ConstraintId::new(),
            kind,
        }
    }

    /// Whether this constraint carries a dimensional value (the sketch's
    /// editable parameters).
    pub fn is_dimensional(&self) -> bool {
        self.kind.is_dimensional()
    }

    /// The dimensional value, if this is a dimensional constraint.
    pub fn dimension_value(&self) -> Option<f64> {
        self.kind.dimension_value()
    }
}

/// The relation of a [`Constraint`], with its operands.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ConstraintKind {
    // -- geometric ---------------------------------------------------------
    /// Two reference points coincide (2 residual rows).
    Coincident {
        /// First point.
        a: PointRef,
        /// Second point.
        b: PointRef,
    },
    /// A line is horizontal (1 row: `y2 − y1 = 0`).
    Horizontal {
        /// The line.
        line: EntityId,
    },
    /// A line is vertical (1 row: `x2 − x1 = 0`).
    Vertical {
        /// The line.
        line: EntityId,
    },
    /// Two lines are parallel (1 row: direction cross product = 0).
    Parallel {
        /// First line.
        a: EntityId,
        /// Second line.
        b: EntityId,
    },
    /// Two lines are perpendicular (1 row: direction dot product = 0).
    Perpendicular {
        /// First line.
        a: EntityId,
        /// Second line.
        b: EntityId,
    },
    /// Tangency between a line and a circle/arc, or two circles/arcs
    /// (1 row, squared form; see module docs).
    Tangent {
        /// First entity (line, circle, or arc).
        a: EntityId,
        /// Second entity (line, circle, or arc).
        b: EntityId,
    },
    /// Two entities have equal magnitude: line length, or circle/arc
    /// radius (1 row).
    Equal {
        /// First entity.
        a: EntityId,
        /// Second entity.
        b: EntityId,
    },
    /// Two circles/arcs share a center (2 rows).
    Concentric {
        /// First circle/arc.
        a: EntityId,
        /// Second circle/arc.
        b: EntityId,
    },
    /// Two points are symmetric about a mirror line: midpoint on the
    /// line + segment perpendicular to it (2 rows).
    Symmetric {
        /// First point.
        p1: PointRef,
        /// Second point.
        p2: PointRef,
        /// The mirror line.
        mirror: EntityId,
    },
    /// A point is the midpoint of a line (2 rows).
    Midpoint {
        /// The point.
        point: PointRef,
        /// The line.
        line: EntityId,
    },
    /// A point lies on a line, circle, or arc (1 row; arc = underlying
    /// circle).
    PointOnCurve {
        /// The point.
        point: PointRef,
        /// The curve.
        curve: EntityId,
    },
    /// Grounds an entity: its parameters leave the solver's variable set
    /// and can never move (0 residual rows — grounding is structural).
    Fixed {
        /// The grounded entity.
        entity: EntityId,
    },

    // -- dimensional -------------------------------------------------------
    /// Point–point distance (1 row: `|pa − pb| − value`). `value > 0`.
    Distance {
        /// First point.
        a: PointRef,
        /// Second point.
        b: PointRef,
        /// Target distance (mm), strictly positive.
        value: f64,
    },
    /// Point–line distance (1 row: signed distance − value). Signed:
    /// positive = left of the line direction.
    DistancePointLine {
        /// The point.
        point: PointRef,
        /// The line.
        line: EntityId,
        /// Target signed distance (mm), finite.
        value: f64,
    },
    /// Horizontal distance between two points (1 row: `(bx − ax) −
    /// value`). Signed.
    DistanceX {
        /// First point.
        a: PointRef,
        /// Second point.
        b: PointRef,
        /// Target horizontal distance (mm), finite (signed).
        value: f64,
    },
    /// Vertical distance between two points (1 row: `(by − ay) − value`).
    /// Signed.
    DistanceY {
        /// First point.
        a: PointRef,
        /// Second point.
        b: PointRef,
        /// Target vertical distance (mm), finite (signed).
        value: f64,
    },
    /// Circle/arc radius (1 row: `r − value`). `value > 0`.
    Radius {
        /// The circle or arc.
        entity: EntityId,
        /// Target radius (mm), strictly positive.
        value: f64,
    },
    /// Circle/arc diameter (1 row: `r − value/2`). `value > 0`.
    Diameter {
        /// The circle or arc.
        entity: EntityId,
        /// Target diameter (mm), strictly positive.
        value: f64,
    },
    /// Angle between two lines (1 row: wrapped signed angle − value).
    /// Any finite value, interpreted modulo 2π.
    Angle {
        /// First line.
        a: EntityId,
        /// Second line.
        b: EntityId,
        /// Target angle (radians), finite.
        value: f64,
    },
}

impl ConstraintKind {
    /// Whether this kind carries an editable dimensional value.
    pub fn is_dimensional(&self) -> bool {
        matches!(
            self,
            ConstraintKind::Distance { .. }
                | ConstraintKind::DistancePointLine { .. }
                | ConstraintKind::DistanceX { .. }
                | ConstraintKind::DistanceY { .. }
                | ConstraintKind::Radius { .. }
                | ConstraintKind::Diameter { .. }
                | ConstraintKind::Angle { .. }
        )
    }

    /// The dimensional value, if this kind is dimensional.
    pub fn dimension_value(&self) -> Option<f64> {
        match self {
            ConstraintKind::Distance { value, .. }
            | ConstraintKind::DistancePointLine { value, .. }
            | ConstraintKind::DistanceX { value, .. }
            | ConstraintKind::DistanceY { value, .. }
            | ConstraintKind::Radius { value, .. }
            | ConstraintKind::Diameter { value, .. }
            | ConstraintKind::Angle { value, .. } => Some(*value),
            _ => None,
        }
    }

    /// The distinct entity ids this constraint references (for cascade
    /// deletion and validation), in first-occurrence order.
    pub fn referenced_entities(&self) -> Vec<EntityId> {
        let mut ids = Vec::new();
        match self {
            ConstraintKind::Coincident { a, b } => {
                ids.push(a.entity);
                ids.push(b.entity);
            }
            ConstraintKind::Horizontal { line }
            | ConstraintKind::Vertical { line }
            | ConstraintKind::Fixed { entity: line } => ids.push(*line),
            ConstraintKind::Parallel { a, b }
            | ConstraintKind::Perpendicular { a, b }
            | ConstraintKind::Tangent { a, b }
            | ConstraintKind::Equal { a, b }
            | ConstraintKind::Concentric { a, b }
            | ConstraintKind::Angle { a, b, .. } => {
                ids.push(*a);
                ids.push(*b);
            }
            ConstraintKind::Symmetric { p1, p2, mirror } => {
                ids.push(p1.entity);
                ids.push(p2.entity);
                ids.push(*mirror);
            }
            ConstraintKind::Midpoint { point, line } => {
                ids.push(point.entity);
                ids.push(*line);
            }
            ConstraintKind::PointOnCurve { point, curve } => {
                ids.push(point.entity);
                ids.push(*curve);
            }
            ConstraintKind::Distance { a, b, .. }
            | ConstraintKind::DistanceX { a, b, .. }
            | ConstraintKind::DistanceY { a, b, .. } => {
                ids.push(a.entity);
                ids.push(b.entity);
            }
            ConstraintKind::DistancePointLine { point, line, .. } => {
                ids.push(point.entity);
                ids.push(*line);
            }
            ConstraintKind::Radius { entity, .. } | ConstraintKind::Diameter { entity, .. } => {
                ids.push(*entity);
            }
        }
        // Deduplicate (an entity may be referenced more than once, e.g. a
        // Symmetric whose mirror is also one of the points), preserving
        // first-occurrence order for determinism.
        let mut seen = std::collections::HashSet::new();
        ids.retain(|id| seen.insert(*id));
        ids
    }

    /// Validates the constraint against the entity kinds it references
    /// (type compatibility + value sanity). Structural existence checks
    /// (dangling references) are done by the caller, which owns the
    /// entity list.
    pub fn validate_semantics(
        &self,
        kind_of: &dyn Fn(EntityId) -> Option<EntityKind>,
    ) -> Result<(), crate::error::SketchError> {
        match self {
            ConstraintKind::Coincident { .. } | ConstraintKind::Fixed { .. } => {
                // Point-reference validity and duplicate-Fixed checks are
                // performed by the sketch (it owns the entity list); these
                // two kinds carry no dimensional value to sanity-check.
            }
            ConstraintKind::Horizontal { line } => {
                require_kind(kind_of, *line, "Horizontal", is_line, "a line")?;
            }
            ConstraintKind::Vertical { line } => {
                require_kind(kind_of, *line, "Vertical", is_line, "a line")?;
            }
            ConstraintKind::Parallel { a, b } => {
                require_kind(kind_of, *a, "Parallel", is_line, "a line")?;
                require_kind(kind_of, *b, "Parallel", is_line, "a line")?;
            }
            ConstraintKind::Perpendicular { a, b } => {
                require_kind(kind_of, *a, "Perpendicular", is_line, "a line")?;
                require_kind(kind_of, *b, "Perpendicular", is_line, "a line")?;
            }
            ConstraintKind::Tangent { a, b } => {
                let ka = lookup(kind_of, *a)?;
                let kb = lookup(kind_of, *b)?;
                let ok = (is_line(&ka) && is_curve(&kb))
                    || (is_curve(&ka) && is_line(&kb))
                    || (is_curve(&ka) && is_curve(&kb));
                if !ok {
                    return Err(crate::error::SketchError::invalid_constraint(format!(
                        "Tangent requires line↔circle/arc or circle/arc↔circle/arc, \
                         got {ka:?} ↔ {kb:?}"
                    )));
                }
            }
            ConstraintKind::Equal { a, b } => {
                let ka = lookup(kind_of, *a)?;
                let kb = lookup(kind_of, *b)?;
                if !(is_line(&ka) && is_line(&kb)) && !(is_curve(&ka) && is_curve(&kb)) {
                    return Err(crate::error::SketchError::invalid_constraint(format!(
                        "Equal requires two lines or two circles/arcs, got {ka:?} and {kb:?}"
                    )));
                }
            }
            ConstraintKind::Concentric { a, b } => {
                require_kind(kind_of, *a, "Concentric", is_curve, "a circle or arc")?;
                require_kind(kind_of, *b, "Concentric", is_curve, "a circle or arc")?;
            }
            ConstraintKind::Symmetric { mirror, .. } => {
                require_kind(kind_of, *mirror, "Symmetric mirror", is_line, "a line")?;
            }
            ConstraintKind::Midpoint { line, .. } => {
                require_kind(kind_of, *line, "Midpoint", is_line, "a line")?;
            }
            ConstraintKind::PointOnCurve { curve, .. } => {
                let kc = lookup(kind_of, *curve)?;
                if !is_line(&kc) && !is_curve(&kc) {
                    return Err(crate::error::SketchError::invalid_constraint(
                        "PointOnCurve requires a line, circle, or arc",
                    ));
                }
            }
            ConstraintKind::Distance { value, .. } => {
                if !value.is_finite() || *value <= 0.0 {
                    return Err(crate::error::SketchError::invalid_input(format!(
                        "Distance value must be positive and finite, got {value}"
                    )));
                }
            }
            ConstraintKind::DistancePointLine { value, .. }
            | ConstraintKind::DistanceX { value, .. }
            | ConstraintKind::DistanceY { value, .. } => {
                if !value.is_finite() {
                    return Err(crate::error::SketchError::invalid_input(format!(
                        "dimensional value must be finite, got {value}"
                    )));
                }
            }
            ConstraintKind::Radius { value, .. } | ConstraintKind::Diameter { value, .. } => {
                if !value.is_finite() || *value <= 0.0 {
                    return Err(crate::error::SketchError::invalid_input(format!(
                        "Radius/Diameter value must be positive and finite, got {value}"
                    )));
                }
            }
            ConstraintKind::Angle { value, .. } => {
                if !value.is_finite() {
                    return Err(crate::error::SketchError::invalid_input(format!(
                        "Angle value must be finite, got {value}"
                    )));
                }
            }
        }
        Ok(())
    }
}

/// Entity kinds accepted by line-only constraints.
fn is_line(k: &EntityKind) -> bool {
    matches!(k, EntityKind::Line { .. })
}

/// Entity kinds accepted by circle/arc constraints.
fn is_curve(k: &EntityKind) -> bool {
    matches!(k, EntityKind::Circle { .. } | EntityKind::Arc { .. })
}

/// Looks up an entity kind, mapping "unknown" to a structured reference
/// error.
fn lookup(
    kind_of: &dyn Fn(EntityId) -> Option<EntityKind>,
    id: EntityId,
) -> Result<EntityKind, crate::error::SketchError> {
    kind_of(id).ok_or_else(|| {
        crate::error::SketchError::invalid_reference(format!(
            "constraint references unknown entity {id}"
        ))
    })
}

/// Requires that entity `id` exists and its kind satisfies `pred`, with a
/// structured error otherwise.
fn require_kind(
    kind_of: &dyn Fn(EntityId) -> Option<EntityKind>,
    id: EntityId,
    what: &str,
    pred: fn(&EntityKind) -> bool,
    want: &str,
) -> Result<(), crate::error::SketchError> {
    let k = lookup(kind_of, id)?;
    if pred(&k) {
        Ok(())
    } else {
        Err(crate::error::SketchError::invalid_constraint(format!(
            "{what} requires {want}, got {k:?}"
        )))
    }
}

/// Validates that a [`PointRef`] resolves against an entity kind (used
/// when adding constraints and when solving).
pub fn validate_point_ref(
    p: &PointRef,
    kind_of: &dyn Fn(EntityId) -> Option<EntityKind>,
) -> Result<(), crate::error::SketchError> {
    let kind = kind_of(p.entity).ok_or_else(|| {
        crate::error::SketchError::invalid_reference(format!(
            "point reference to unknown entity {}",
            p.entity
        ))
    })?;
    if crate::geometry::resolve_point_ref(&kind, p).is_none() {
        return Err(crate::error::SketchError::invalid_constraint(format!(
            "point {:?} is not a valid reference point of {kind:?}",
            p.which
        )));
    }
    Ok(())
}

/// Convenience: the angle constraint's operands must both be lines; kept
/// here so tests can assert the rule without duplicating the matcher.
pub fn angle_operand_error() -> crate::error::SketchError {
    crate::error::SketchError::invalid_constraint("Angle requires two lines")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::id::EntityId;

    #[test]
    fn dimensional_kinds_report_values() {
        let c = Constraint::new(ConstraintKind::Radius {
            entity: EntityId::new(),
            value: 5.0,
        });
        assert!(c.is_dimensional());
        assert_eq!(c.dimension_value(), Some(5.0));
        let g = Constraint::new(ConstraintKind::Horizontal {
            line: EntityId::new(),
        });
        assert!(!g.is_dimensional());
        assert_eq!(g.dimension_value(), None);
    }

    #[test]
    fn referenced_entities_are_collected() {
        let e1 = EntityId::new();
        let e2 = EntityId::new();
        let c = ConstraintKind::Symmetric {
            p1: PointRef::new(e1, crate::geometry::CurvePoint::Start),
            p2: PointRef::new(e2, crate::geometry::CurvePoint::End),
            mirror: e1,
        };
        let mut refs = c.referenced_entities();
        refs.sort();
        let mut expected = vec![e1, e2];
        expected.sort();
        assert_eq!(refs, expected);
    }

    #[test]
    fn semantic_validation_rejects_type_mismatches() {
        let line = EntityId::new();
        let circle = EntityId::new();
        let kinds = |id: EntityId| match id {
            _ if id == line => Some(EntityKind::Line {
                x1: 0.0,
                y1: 0.0,
                x2: 1.0,
                y2: 0.0,
            }),
            _ if id == circle => Some(EntityKind::Circle {
                cx: 0.0,
                cy: 0.0,
                r: 1.0,
            }),
            _ => None,
        };
        // Horizontal on a circle: invalid.
        let c = ConstraintKind::Horizontal { line: circle };
        assert!(c.validate_semantics(&kinds).is_err());
        // Parallel line↔circle: invalid.
        let c = ConstraintKind::Parallel { a: line, b: circle };
        assert!(c.validate_semantics(&kinds).is_err());
        // Tangent line↔circle: valid.
        let c = ConstraintKind::Tangent { a: line, b: circle };
        assert!(c.validate_semantics(&kinds).is_ok());
        // Equal line↔circle: invalid.
        let c = ConstraintKind::Equal { a: line, b: circle };
        assert!(c.validate_semantics(&kinds).is_err());
        // Unknown entity: invalid reference.
        let c = ConstraintKind::Horizontal {
            line: EntityId::new(),
        };
        let err = c.validate_semantics(&kinds).unwrap_err();
        assert_eq!(err.kind, crate::error::SketchErrorKind::InvalidReference);
    }

    #[test]
    fn dimensional_values_are_validated() {
        let e = EntityId::new();
        let none = |_id: EntityId| None;
        let c = ConstraintKind::Distance {
            a: PointRef::new(e, crate::geometry::CurvePoint::Start),
            b: PointRef::new(e, crate::geometry::CurvePoint::Start),
            value: -1.0,
        };
        assert!(c.validate_semantics(&none).is_err());
        let c = ConstraintKind::Radius {
            entity: e,
            value: f64::NAN,
        };
        assert!(c.validate_semantics(&none).is_err());
    }
}
