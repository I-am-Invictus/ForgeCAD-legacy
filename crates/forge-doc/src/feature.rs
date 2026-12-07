//! Features: ordered, parameterized history entries.
//!
//! Each Part Studio owns exactly **one shared ordered feature history**
//! (AGENTS.md §3.6, `DOCUMENT_MODEL.md` §2). A feature is
//! `{ id, name, kind, outputs, status }`:
//!
//! - `kind` carries the feature's parameters (Phase 1 seed features:
//!   box, cylinder; Phase 2+ adds sketch/extrude variants),
//! - `outputs` lists the bodies the feature creates, by stable ID,
//! - `status` tracks recompute state for the Phase 6 history engine.
//!
//! Feature ordering in the history is the user-visible truth; the explicit
//! dependency graph arrives in Phase 6 without changing this shape.

use serde::{Deserialize, Serialize};

use forge_sketch::Sketch;

use crate::error::DocError;
use crate::id::{BodyId, FeatureId};

/// A single entry in a Part Studio's feature history.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Feature {
    /// Stable identifier; never reused or renumbered.
    pub id: FeatureId,
    /// User-visible name (auto-generated at creation, e.g. `Box 1`).
    pub name: String,
    /// The operation kind and its parameters.
    pub kind: FeatureKind,
    /// Bodies created by this feature, in creation order, by stable ID.
    /// Phase 1 seed features produce exactly one body.
    pub outputs: Vec<BodyId>,
    /// Recompute state; Phase 1 features are always [`FeatureStatus::UpToDate`]
    /// (no edit/recompute flow exists yet).
    pub status: FeatureStatus,
}

impl Feature {
    /// Creates a feature with a fresh identifier and [`FeatureStatus::UpToDate`].
    pub fn new(name: impl Into<String>, kind: FeatureKind) -> Self {
        Self {
            id: FeatureId::new(),
            name: name.into(),
            kind,
            outputs: Vec::new(),
            status: FeatureStatus::UpToDate,
        }
    }

    /// Validates the feature's parameters (finite, positive where required).
    pub fn validate_parameters(&self) -> Result<(), DocError> {
        match &self.kind {
            FeatureKind::Box(p) => p.validate(),
            FeatureKind::Cylinder(p) => p.validate(),
            FeatureKind::Sketch(s) => s.validate_structural().map_err(|e| {
                DocError::invalid_document(format!(
                    "feature {} has an invalid sketch: {e}",
                    self.id
                ))
            }),
        }
    }
}

/// The operation kind of a feature, with its parameters.
///
/// Phase 1 seed primitives plus the Phase 2 sketch. Extrude/cut/revolve
/// variants are added in Phase 3; the enum is the extension point (additive
/// changes keep `format_version` 1 loadable until a migration boundary is
/// reached).
///
/// Not `Copy`: [`FeatureKind::Sketch`] owns a `Vec`-bearing [`Sketch`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum FeatureKind {
    /// Axis-aligned box primitive.
    Box(BoxParameters),
    /// Cylinder primitive (axis +Z, base circle centered at `position`).
    Cylinder(CylinderParameters),
    /// A parametric 2D sketch: entities + constraints + solved geometry.
    ///
    /// A sketch is a history entry that produces **no solid body**; its
    /// solved 2D geometry is consumed by downstream features (extrude/cut in
    /// Phase 3+). It carries no `outputs` (see `PartStudio::validate`).
    Sketch(Sketch),
}

/// Parameters of the box seed feature (mm).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BoxParameters {
    /// Box dimensions `[sx, sy, sz]`, all strictly positive.
    pub size: [f64; 3],
    /// Position of the box corner (translation applied to the
    /// origin-anchored primitive), in mm.
    pub position: [f64; 3],
}

impl BoxParameters {
    /// Validates: all size components strictly positive, everything finite.
    pub fn validate(&self) -> Result<(), DocError> {
        for (i, &v) in self.size.iter().enumerate() {
            if !v.is_finite() {
                return Err(DocError::invalid_document(format!(
                    "box size[{i}] must be finite, got {v}"
                )));
            }
            if v <= 0.0 {
                return Err(DocError::invalid_document(format!(
                    "box size[{i}] must be positive, got {v}"
                )));
            }
        }
        for (i, &v) in self.position.iter().enumerate() {
            if !v.is_finite() {
                return Err(DocError::invalid_document(format!(
                    "box position[{i}] must be finite, got {v}"
                )));
            }
        }
        Ok(())
    }
}

/// Parameters of the cylinder seed feature (mm).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CylinderParameters {
    /// Radius, strictly positive.
    pub radius: f64,
    /// Height along +Z, strictly positive.
    pub height: f64,
    /// Position of the base-circle center (translation applied to the
    /// origin-anchored primitive), in mm.
    pub position: [f64; 3],
}

impl CylinderParameters {
    /// Validates: radius and height strictly positive, everything finite.
    pub fn validate(&self) -> Result<(), DocError> {
        if !self.radius.is_finite() || self.radius <= 0.0 {
            return Err(DocError::invalid_document(format!(
                "cylinder radius must be positive and finite, got {}",
                self.radius
            )));
        }
        if !self.height.is_finite() || self.height <= 0.0 {
            return Err(DocError::invalid_document(format!(
                "cylinder height must be positive and finite, got {}",
                self.height
            )));
        }
        for (i, &v) in self.position.iter().enumerate() {
            if !v.is_finite() {
                return Err(DocError::invalid_document(format!(
                    "cylinder position[{i}] must be finite, got {v}"
                )));
            }
        }
        Ok(())
    }
}

/// Recompute state of a feature in the history.
///
/// Phase 1 only ever produces [`FeatureStatus::UpToDate`]; the other
/// variants exist so the Phase 6 history engine can adopt them without a
/// format change.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum FeatureStatus {
    /// The feature's geometry matches its parameters.
    UpToDate,
    /// Parameters changed; geometry must be recomputed.
    RecomputeNeeded,
    /// Evaluation failed; the string carries the structured error context.
    Errored(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn box_parameters_reject_non_positive_and_non_finite() {
        let mut p = BoxParameters {
            size: [1.0, 2.0, 3.0],
            position: [0.0; 3],
        };
        assert!(p.validate().is_ok());
        p.size[0] = 0.0;
        assert_eq!(
            p.validate().unwrap_err().kind,
            crate::error::DocErrorKind::InvalidDocument
        );
        p.size[0] = -1.0;
        assert!(p.validate().is_err());
        p.size[0] = f64::NAN;
        assert!(p.validate().is_err());
        p.size = [1.0; 3];
        p.position[1] = f64::INFINITY;
        assert!(p.validate().is_err());
    }

    #[test]
    fn cylinder_parameters_reject_bad_values() {
        let mut p = CylinderParameters {
            radius: 5.0,
            height: 10.0,
            position: [0.0; 3],
        };
        assert!(p.validate().is_ok());
        p.radius = 0.0;
        assert!(p.validate().is_err());
        p.radius = 5.0;
        p.height = -3.0;
        assert!(p.validate().is_err());
    }
}
