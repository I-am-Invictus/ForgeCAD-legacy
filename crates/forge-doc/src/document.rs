//! The document model: [`Document`] → [`PartStudio`] → bodies + one shared
//! ordered feature history.
//!
//! Ownership boundaries (`DOCUMENT_MODEL.md` §1, AGENTS.md §3.5–3.7):
//!
//! - A document contains multiple **independent Part Studios**.
//! - A Part Studio contains multiple **independent bodies** and exactly
//!   **one shared ordered feature history** — the history belongs to the
//!   Part Studio, never to individual bodies.
//! - Bodies belong to exactly one Part Studio; features reference objects
//!   only by stable ID.
//! - Part Studios are independent: no cross-Part-Studio references
//!   (assemblies are out of scope, AGENTS.md §3.8).

use serde::{Deserialize, Serialize};

use forge_sketch::Sketch;

use crate::body::Body;
use crate::error::DocError;
use crate::feature::{BoxParameters, CylinderParameters, Feature, FeatureKind};
use crate::id::{BodyId, DocumentId, FeatureId, PartStudioId};

/// The persistence root of a ForgeCAD model.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Document {
    /// Stable identifier; never reused or renumbered.
    pub id: DocumentId,
    /// User-visible document name.
    pub name: String,
    /// Independent Part Studios, in creation order.
    pub part_studios: Vec<PartStudio>,
}

impl Document {
    /// Creates an empty document with a fresh identifier and no Part
    /// Studios.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            id: DocumentId::new(),
            name: name.into(),
            part_studios: Vec::new(),
        }
    }

    /// Appends a new Part Studio with the given name and returns its ID.
    /// The studio starts with an empty history, no bodies, and default
    /// reference geometry (origin + Front/Top/Right planes).
    pub fn add_part_studio(&mut self, name: impl Into<String>) -> PartStudioId {
        let studio = PartStudio::new(name);
        let id = studio.id;
        self.part_studios.push(studio);
        id
    }

    /// Looks up a Part Studio by ID.
    pub fn part_studio(&self, id: PartStudioId) -> Option<&PartStudio> {
        self.part_studios.iter().find(|s| s.id == id)
    }

    /// Mutable lookup of a Part Studio by ID.
    pub fn part_studio_mut(&mut self, id: PartStudioId) -> Option<&mut PartStudio> {
        self.part_studios.iter_mut().find(|s| s.id == id)
    }

    /// Removes a Part Studio with all its features and bodies. Other Part
    /// Studios are untouched (independence invariant). Errors if the ID is
    /// unknown.
    pub fn remove_part_studio(&mut self, id: PartStudioId) -> Result<(), DocError> {
        let idx = self
            .part_studios
            .iter()
            .position(|s| s.id == id)
            .ok_or_else(|| DocError::invalid_document(format!("unknown Part Studio {id}")))?;
        self.part_studios.remove(idx);
        Ok(())
    }

    /// Finds the Part Studio + body for a body ID.
    pub fn find_body(&self, body_id: BodyId) -> Option<(&PartStudio, &Body)> {
        self.part_studios
            .iter()
            .find_map(|s| s.bodies.iter().find(|b| b.id == body_id).map(|b| (s, b)))
    }

    /// Validates every document invariant (see [`PartStudio::validate`]).
    pub fn validate(&self) -> Result<(), DocError> {
        if self.name.is_empty() {
            return Err(DocError::invalid_document(
                "document name must not be empty",
            ));
        }
        let mut seen_studios = std::collections::HashSet::new();
        for studio in &self.part_studios {
            if !seen_studios.insert(studio.id) {
                return Err(DocError::invalid_document(format!(
                    "duplicate Part Studio ID {}",
                    studio.id
                )));
            }
            studio.validate()?;
        }
        Ok(())
    }
}

/// An independent modeling environment: bodies + one shared ordered
/// feature history + reference geometry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PartStudio {
    /// Stable identifier; never reused or renumbered.
    pub id: PartStudioId,
    /// User-visible name (e.g. `Part Studio 1`).
    pub name: String,
    /// The one shared ordered feature history of this Part Studio. Order
    /// is the user-visible truth (evaluation order in Phase 6).
    pub features: Vec<Feature>,
    /// Independent solid bodies created by the history.
    pub bodies: Vec<Body>,
    /// Origin and reference planes (data only; consumed by Phase 2
    /// sketching).
    pub reference: ReferenceGeometry,
}

impl PartStudio {
    /// Creates an empty Part Studio with default reference geometry.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            id: PartStudioId::new(),
            name: name.into(),
            features: Vec::new(),
            bodies: Vec::new(),
            reference: ReferenceGeometry::default(),
        }
    }

    /// Appends a box feature (auto-named `Box n`) that creates one body
    /// (named like the feature). Validates parameters first; on error the
    /// history is left untouched (atomic).
    pub fn add_box_feature(
        &mut self,
        params: BoxParameters,
    ) -> Result<(FeatureId, BodyId), DocError> {
        params.validate()?;
        let name = self.next_feature_name("Box");
        let mut feature = Feature::new(name, FeatureKind::Box(params));
        let body = Body::new(feature.name.clone(), feature.id);
        feature.outputs.push(body.id);
        let (feature_id, body_id) = (feature.id, body.id);
        self.features.push(feature);
        self.bodies.push(body);
        Ok((feature_id, body_id))
    }

    /// Appends a cylinder feature (auto-named `Cylinder n`) that creates
    /// one body. Validates parameters first; atomic on error.
    pub fn add_cylinder_feature(
        &mut self,
        params: CylinderParameters,
    ) -> Result<(FeatureId, BodyId), DocError> {
        params.validate()?;
        let name = self.next_feature_name("Cylinder");
        let mut feature = Feature::new(name, FeatureKind::Cylinder(params));
        let body = Body::new(feature.name.clone(), feature.id);
        feature.outputs.push(body.id);
        let (feature_id, body_id) = (feature.id, body.id);
        self.features.push(feature);
        self.bodies.push(body);
        Ok((feature_id, body_id))
    }

    /// Appends a sketch feature (auto-named `Sketch n`). Unlike the seed
    /// primitives, a sketch produces **no solid body**: it stores 2D
    /// constraint geometry (solved in place by `forge-sketch`) consumed by
    /// downstream features (extrude/cut in Phase 3+). Its `outputs` stay
    /// empty, which [`PartStudio::validate`] permits for sketch features
    /// only.
    ///
    /// The sketch is expected to be structurally valid (it is built through
    /// the validated `forge-sketch` API); [`PartStudio::validate`] re-checks
    /// it defensively on every document validation.
    pub fn add_sketch_feature(&mut self, sketch: Sketch) -> FeatureId {
        let name = self.next_feature_name("Sketch");
        let feature = Feature::new(name, FeatureKind::Sketch(sketch));
        let feature_id = feature.id;
        self.features.push(feature);
        feature_id
    }

    /// Removes a feature and every body it created. Unrelated bodies and
    /// features are untouched. Errors if the ID is unknown.
    pub fn remove_feature(&mut self, feature_id: FeatureId) -> Result<(), DocError> {
        let idx = self
            .features
            .iter()
            .position(|f| f.id == feature_id)
            .ok_or_else(|| DocError::invalid_document(format!("unknown feature {feature_id}")))?;
        let feature = self.features.remove(idx);
        for body_id in &feature.outputs {
            self.bodies.retain(|b| b.id != *body_id);
        }
        Ok(())
    }

    /// Removes a body and the feature that created it (the feature is the
    /// body's only source; keeping it would recreate the body on the next
    /// re-evaluation). Unrelated bodies are untouched (independence
    /// invariant, AC-1.8). Errors if the ID is unknown.
    pub fn remove_body(&mut self, body_id: BodyId) -> Result<(), DocError> {
        let body = self
            .bodies
            .iter()
            .find(|b| b.id == body_id)
            .ok_or_else(|| DocError::invalid_document(format!("unknown body {body_id}")))?
            .clone();
        self.remove_feature(body.created_by)
    }

    /// Auto-generates the next feature name of a kind (`Box 1`, `Box 2`,
    /// ...), independent of other kinds.
    fn next_feature_name(&self, base: &str) -> String {
        let n = self
            .features
            .iter()
            .filter(|f| f.name.starts_with(&format!("{base} ")))
            .count()
            + 1;
        format!("{base} {n}")
    }

    /// Validates this Part Studio's invariants:
    ///
    /// - unique feature/body IDs,
    /// - every feature output references a body of this studio,
    /// - every body's `created_by` references a feature of this studio,
    /// - feature parameters are valid,
    /// - body/feature provenance is consistent both ways.
    pub fn validate(&self) -> Result<(), DocError> {
        if self.name.is_empty() {
            return Err(DocError::invalid_document(
                "Part Studio name must not be empty",
            ));
        }
        let mut seen_features = std::collections::HashSet::new();
        for feature in &self.features {
            if !seen_features.insert(feature.id) {
                return Err(DocError::invalid_document(format!(
                    "duplicate feature ID {}",
                    feature.id
                )));
            }
            feature.validate_parameters()?;
            // Every feature must produce at least one body — except a sketch,
            // which is 2D constraint geometry consumed by downstream features
            // (Phase 3+) and legitimately has no solid outputs.
            if feature.outputs.is_empty() && !matches!(feature.kind, FeatureKind::Sketch(_)) {
                return Err(DocError::invalid_document(format!(
                    "feature {} creates no bodies",
                    feature.id
                )));
            }
        }
        let feature_ids: std::collections::HashSet<FeatureId> =
            self.features.iter().map(|f| f.id).collect();
        let body_ids: std::collections::HashSet<BodyId> =
            self.bodies.iter().map(|b| b.id).collect();
        if body_ids.len() != self.bodies.len() {
            return Err(DocError::invalid_document("duplicate body ID"));
        }
        // Every feature output must be a body of this studio, and every
        // body must be produced by exactly one feature of this studio.
        let mut produced: std::collections::HashMap<BodyId, usize> =
            std::collections::HashMap::new();
        for feature in &self.features {
            for body_id in &feature.outputs {
                if !body_ids.contains(body_id) {
                    return Err(DocError::invalid_document(format!(
                        "feature {} outputs unknown body {body_id}",
                        feature.id
                    )));
                }
                *produced.entry(*body_id).or_default() += 1;
            }
        }
        for body in &self.bodies {
            if !feature_ids.contains(&body.created_by) {
                return Err(DocError::invalid_document(format!(
                    "body {} references unknown creating feature {}",
                    body.id, body.created_by
                )));
            }
            match produced.get(&body.id) {
                Some(1) => {}
                Some(n) => {
                    return Err(DocError::invalid_document(format!(
                        "body {} is created by {n} features",
                        body.id
                    )))
                }
                None => {
                    return Err(DocError::invalid_document(format!(
                        "body {} is not created by any feature",
                        body.id
                    )))
                }
            }
        }
        Ok(())
    }
}

/// Reference geometry of a Part Studio: origin + the three default
/// reference planes. Pure data — no kernel geometry — consumed by Phase 2
/// sketching. Plane conventions (mm, right-handed, +Z up):
///
/// - **Top**: the XY plane, normal `+Z`.
/// - **Front**: the XZ plane, normal `-Y`.
/// - **Right**: the YZ plane, normal `+X`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReferenceGeometry {
    /// Origin point (mm).
    pub origin: [f64; 3],
    /// The default reference planes, in fixed order Top, Front, Right.
    pub planes: Vec<ReferencePlane>,
}

impl Default for ReferenceGeometry {
    fn default() -> Self {
        Self {
            origin: [0.0, 0.0, 0.0],
            planes: vec![
                ReferencePlane {
                    name: "Top".to_string(),
                    origin: [0.0, 0.0, 0.0],
                    normal: [0.0, 0.0, 1.0],
                },
                ReferencePlane {
                    name: "Front".to_string(),
                    origin: [0.0, 0.0, 0.0],
                    normal: [0.0, -1.0, 0.0],
                },
                ReferencePlane {
                    name: "Right".to_string(),
                    origin: [0.0, 0.0, 0.0],
                    normal: [1.0, 0.0, 0.0],
                },
            ],
        }
    }
}

/// A named reference plane (data only: origin point + unit normal).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReferencePlane {
    /// Plane name (`Top`, `Front`, `Right`, ...).
    pub name: String,
    /// Point on the plane (mm).
    pub origin: [f64; 3],
    /// Unit normal of the plane.
    pub normal: [f64; 3],
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_params() -> BoxParameters {
        BoxParameters {
            size: [2.0, 3.0, 4.0],
            position: [0.0, 0.0, 0.0],
        }
    }

    #[test]
    fn auto_naming_is_per_kind_and_sequential() {
        let mut studio = PartStudio::new("Part Studio 1");
        let (f1, _) = studio.add_box_feature(sample_params()).unwrap();
        let (f2, _) = studio
            .add_cylinder_feature(CylinderParameters {
                radius: 1.0,
                height: 2.0,
                position: [0.0, 0.0, 0.0],
            })
            .unwrap();
        let (f3, _) = studio.add_box_feature(sample_params()).unwrap();
        assert_eq!(studio.features[0].name, "Box 1");
        assert_eq!(studio.features[1].name, "Cylinder 1");
        assert_eq!(studio.features[2].name, "Box 2");
        assert_ne!(f1, f2);
        assert_ne!(f1, f3);
    }

    #[test]
    fn invalid_parameters_leave_history_untouched() {
        let mut studio = PartStudio::new("Part Studio 1");
        let bad = BoxParameters {
            size: [-1.0, 1.0, 1.0],
            position: [0.0; 3],
        };
        assert!(studio.add_box_feature(bad).is_err());
        assert!(studio.features.is_empty());
        assert!(studio.bodies.is_empty());
    }

    #[test]
    fn remove_body_removes_only_its_own_feature_and_body() {
        let mut studio = PartStudio::new("Part Studio 1");
        let (_, body_a) = studio.add_box_feature(sample_params()).unwrap();
        let (_, body_b) = studio.add_box_feature(sample_params()).unwrap();
        assert_eq!(studio.features.len(), 2);
        studio.remove_body(body_a).unwrap();
        assert_eq!(studio.features.len(), 1);
        assert_eq!(studio.bodies.len(), 1);
        assert_eq!(studio.bodies[0].id, body_b);
        assert!(studio.validate().is_ok());
        assert!(studio.remove_body(body_a).is_err()); // already gone
    }

    #[test]
    fn dangling_feature_output_is_invalid() {
        let mut studio = PartStudio::new("Part Studio 1");
        let (_, _) = studio.add_box_feature(sample_params()).unwrap();
        // Corrupt: point a feature output at a foreign body ID.
        studio.features[0].outputs[0] = BodyId::new();
        assert_eq!(
            studio.validate().unwrap_err().kind,
            crate::error::DocErrorKind::InvalidDocument
        );
    }

    #[test]
    fn orphan_body_is_invalid() {
        let mut studio = PartStudio::new("Part Studio 1");
        let (_, body) = studio.add_box_feature(sample_params()).unwrap();
        // Corrupt: body claims a non-existent creator.
        let mut orphan = studio.bodies[0].clone();
        orphan.id = body;
        orphan.created_by = FeatureId::new();
        studio.bodies = vec![orphan];
        assert!(studio.validate().is_err());
    }

    #[test]
    fn sketch_feature_is_added_without_bodies() {
        let mut studio = PartStudio::new("Part Studio 1");
        let fid = studio.add_sketch_feature(Sketch::new(forge_sketch::SketchPlane::Top));
        assert_eq!(studio.features.len(), 1);
        assert_eq!(studio.features[0].name, "Sketch 1");
        assert_eq!(studio.features[0].id, fid);
        assert!(matches!(studio.features[0].kind, FeatureKind::Sketch(_)));
        // A sketch produces no solid body.
        assert!(studio.features[0].outputs.is_empty());
        assert!(studio.bodies.is_empty());
        assert!(studio.validate().is_ok());
    }

    #[test]
    fn sketch_feature_auto_names_sequentially_and_independently() {
        let mut studio = PartStudio::new("Part Studio 1");
        studio.add_sketch_feature(Sketch::new(forge_sketch::SketchPlane::Top));
        studio.add_sketch_feature(Sketch::new(forge_sketch::SketchPlane::Top));
        studio.add_box_feature(sample_params()).unwrap();
        studio.add_sketch_feature(Sketch::new(forge_sketch::SketchPlane::Top));
        assert_eq!(studio.features[0].name, "Sketch 1");
        assert_eq!(studio.features[1].name, "Sketch 2");
        assert_eq!(studio.features[2].name, "Box 1");
        assert_eq!(studio.features[3].name, "Sketch 3");
        assert!(studio.validate().is_ok());
    }

    #[test]
    fn sketch_feature_mixed_with_bodies_validates() {
        let mut studio = PartStudio::new("Part Studio 1");
        studio.add_box_feature(sample_params()).unwrap();
        studio.add_sketch_feature(Sketch::new(forge_sketch::SketchPlane::Top));
        assert_eq!(studio.features.len(), 2);
        assert_eq!(studio.bodies.len(), 1); // only the box creates a body
        assert!(studio.validate().is_ok());
    }

    #[test]
    fn remove_sketch_feature_leaves_bodies_untouched() {
        let mut studio = PartStudio::new("Part Studio 1");
        let (_, body) = studio.add_box_feature(sample_params()).unwrap();
        let fid = studio.add_sketch_feature(Sketch::new(forge_sketch::SketchPlane::Top));
        studio.remove_feature(fid).unwrap();
        assert_eq!(studio.features.len(), 1);
        assert_eq!(studio.bodies.len(), 1);
        assert_eq!(studio.bodies[0].id, body);
        assert!(studio.validate().is_ok());
    }

    #[test]
    fn corrupt_sketch_feature_fails_validation() {
        let mut studio = PartStudio::new("Part Studio 1");
        let mut sketch = Sketch::new(forge_sketch::SketchPlane::Top);
        // Bypass the validated API: insert a constraint referencing a
        // non-existent entity (simulating a corrupted persisted sketch).
        sketch.constraints.push(forge_sketch::Constraint::new(
            forge_sketch::ConstraintKind::Horizontal {
                line: forge_sketch::EntityId::new(),
            },
        ));
        studio.add_sketch_feature(sketch);
        assert!(studio.validate().is_err());
    }
}
