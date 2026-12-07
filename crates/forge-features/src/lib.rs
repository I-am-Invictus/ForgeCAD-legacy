//! ForgeCAD feature evaluation: seed primitives and the ordered history
//! runner (Phase 1 scope, `PHASE_1.md` §2.3).
//!
//! The history runner re-evaluates a document's Part Studio feature
//! histories through the geometry kernel and maps every body to a fresh
//! [`SolidHandle`]. Evaluation order is history order (Part Studio order,
//! then feature order) — the user-visible truth (`DOCUMENT_MODEL.md` §2).
//! The explicit dependency graph arrives in Phase 6; order remains correct
//! for sequentially-created models without it.
//!
//! Phase 1 seed features (box, cylinder) each create exactly one body.
//! Kernel failures propagate as structured [`FeatureError`]s identifying
//! the failing feature (AGENTS.md §4, SYSTEM_OVERVIEW §6: no fallback
//! geometry, no silent success).
//!
//! # Units
//!
//! Millimeters throughout, per `ENGINEERING_STANDARDS.md` §6.

use forge_doc::{BodyId, Document, Feature, FeatureId, FeatureKind};
use forge_kernel::{GeometryKernel, KernelError, SolidHandle, Vector3};

/// One body's evaluated geometry: its stable document ID paired with the
/// kernel handle of its solid from the current evaluation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BodyGeometry {
    /// Stable body identifier from the document.
    pub body_id: BodyId,
    /// Kernel handle of the evaluated solid (valid for the kernel
    /// instance that produced it).
    pub handle: SolidHandle,
}

/// The result of evaluating a document: every body mapped to its solid,
/// in deterministic order (Part Studio order, then feature order, then
/// output order).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Evaluation {
    /// Body geometry entries, deterministically ordered.
    pub bodies: Vec<BodyGeometry>,
}

impl Evaluation {
    /// Looks up the handle for a body ID.
    pub fn handle_for(&self, body_id: BodyId) -> Option<SolidHandle> {
        self.bodies
            .iter()
            .find(|b| b.body_id == body_id)
            .map(|b| b.handle)
    }
}

/// A structured feature-evaluation failure: which feature failed and why.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum FeatureError {
    /// The document violated an invariant before evaluation could start.
    #[error("document rejected: {source}")]
    Document {
        /// The underlying document error.
        source: forge_doc::DocError,
    },
    /// A feature's kernel operation failed.
    #[error("feature {feature_id} ({name}) failed to evaluate: {source}")]
    Evaluation {
        /// The feature that failed.
        feature_id: FeatureId,
        /// The feature's name (for user-facing messages).
        name: String,
        /// The underlying kernel error.
        #[source]
        source: KernelError,
    },
}

impl FeatureError {
    /// The ID of the feature that failed, if the failure is feature-scoped.
    pub fn feature_id(&self) -> Option<FeatureId> {
        match self {
            FeatureError::Document { .. } => None,
            FeatureError::Evaluation { feature_id, .. } => Some(*feature_id),
        }
    }
}

/// Re-evaluates every feature of every Part Studio of `document` through
/// `kernel`, returning the body → handle mapping.
///
/// The document is validated first (defense in depth: callers should
/// validate too, but evaluation must never build from a corrupt tree).
/// On any kernel failure the error identifies the failing feature; no
/// partial results are returned.
pub fn evaluate(
    kernel: &mut dyn GeometryKernel,
    document: &Document,
) -> Result<Evaluation, FeatureError> {
    document
        .validate()
        .map_err(|source| FeatureError::Document { source })?;

    let mut bodies = Vec::new();
    for studio in &document.part_studios {
        for feature in &studio.features {
            // A sketch feature yields no solid (`None`); it contributes no
            // bodies and is skipped (its 2D geometry is consumed by Phase 3+
            // features, not evaluated into a solid here).
            let Some(handle) = build_feature(kernel, feature)? else {
                continue;
            };
            for &body_id in &feature.outputs {
                bodies.push(BodyGeometry { body_id, handle });
            }
        }
    }
    Ok(Evaluation { bodies })
}

/// Builds the solid for one feature, if it produces one. Seed features
/// create exactly one body (`Some(handle)`); a sketch produces no solid
/// (`None`) — it is 2D constraint geometry consumed by downstream features.
fn build_feature(
    kernel: &mut dyn GeometryKernel,
    feature: &Feature,
) -> Result<Option<SolidHandle>, FeatureError> {
    let fail = |source: KernelError| FeatureError::Evaluation {
        feature_id: feature.id,
        name: feature.name.clone(),
        source,
    };
    match &feature.kind {
        FeatureKind::Box(params) => {
            let handle = kernel.make_box(to_vector(params.size)).map_err(fail)?;
            Ok(Some(apply_position(
                kernel,
                handle,
                params.position,
                feature,
            )?))
        }
        FeatureKind::Cylinder(params) => {
            let handle = kernel
                .make_cylinder(params.radius, params.height)
                .map_err(fail)?;
            Ok(Some(apply_position(
                kernel,
                handle,
                params.position,
                feature,
            )?))
        }
        // A sketch holds solved 2D constraint geometry, not a solid; it
        // contributes no body to the evaluation (Phase 3+ features consume
        // it). No kernel call is made — never fabricate geometry.
        FeatureKind::Sketch(_) => Ok(None),
    }
}

/// Translates an origin-anchored primitive to its feature position. A
/// zero position skips the kernel call (the primitive is already placed).
fn apply_position(
    kernel: &mut dyn GeometryKernel,
    handle: SolidHandle,
    position: [f64; 3],
    feature: &Feature,
) -> Result<SolidHandle, FeatureError> {
    if position == [0.0, 0.0, 0.0] {
        return Ok(handle);
    }
    kernel
        .translate(handle, to_vector(position))
        .map_err(|source| FeatureError::Evaluation {
            feature_id: feature.id,
            name: feature.name.clone(),
            source,
        })
}

fn to_vector(v: [f64; 3]) -> Vector3 {
    Vector3::new(v[0], v[1], v[2])
}

/// Convenience re-export so callers do not need to name the parameter
/// types for the seed features.
pub use forge_doc::{BoxParameters, CylinderParameters};

#[cfg(test)]
mod tests {
    use super::*;
    use forge_kernel_truck::TruckKernel;

    fn sample_doc() -> Document {
        let mut doc = Document::new("Feature Tests");
        let studio = doc.add_part_studio("Part Studio 1");
        let ps = doc.part_studio_mut(studio).unwrap();
        ps.add_box_feature(BoxParameters {
            size: [2.0, 3.0, 4.0],
            position: [10.0, 0.0, 0.0],
        })
        .unwrap();
        ps.add_cylinder_feature(CylinderParameters {
            radius: 5.0,
            height: 10.0,
            position: [0.0, 0.0, 0.0],
        })
        .unwrap();
        doc
    }

    #[test]
    fn evaluate_maps_every_body_to_a_solid() {
        let doc = sample_doc();
        let mut kernel = TruckKernel::new();
        let eval = evaluate(&mut kernel, &doc).unwrap();
        assert_eq!(eval.bodies.len(), 2);
        for bg in &eval.bodies {
            let volume = kernel.volume(bg.handle).unwrap();
            assert!(volume > 0.0);
        }
        // Deterministic order: history order.
        let expected: Vec<BodyId> = doc.part_studios[0]
            .features
            .iter()
            .flat_map(|f| f.outputs.iter().copied())
            .collect();
        let actual: Vec<BodyId> = eval.bodies.iter().map(|b| b.body_id).collect();
        assert_eq!(actual, expected);
    }

    #[test]
    fn positioned_box_lands_at_its_position() {
        let mut doc = Document::new("Position Test");
        let studio = doc.add_part_studio("Part Studio 1");
        doc.part_studio_mut(studio)
            .unwrap()
            .add_box_feature(BoxParameters {
                size: [1.0, 1.0, 1.0],
                position: [100.0, 0.0, 0.0],
            })
            .unwrap();
        let mut kernel = TruckKernel::new();
        let eval = evaluate(&mut kernel, &doc).unwrap();
        let handle = eval.bodies[0].handle;
        // Edge segments must all sit near x=100..101.
        let segs = kernel.edge_segments(handle, 1).unwrap();
        let xs: Vec<f64> = segs
            .as_chunks::<6>()
            .0
            .iter()
            .flat_map(|s| [s[0], s[3]])
            .collect();
        assert!(xs.iter().all(|x| *x >= 99.999 && *x <= 101.001));
    }

    #[test]
    fn empty_document_evaluates_to_empty() {
        let doc = Document::new("Empty");
        let mut kernel = TruckKernel::new();
        let eval = evaluate(&mut kernel, &doc).unwrap();
        assert!(eval.bodies.is_empty());
    }

    #[test]
    fn invalid_document_is_rejected_before_evaluation() {
        let mut doc = sample_doc();
        doc.part_studios[0].features[0].outputs[0] = BodyId::new(); // dangling
        let mut kernel = TruckKernel::new();
        let err = evaluate(&mut kernel, &doc).unwrap_err();
        assert!(matches!(err, FeatureError::Document { .. }));
        assert_eq!(err.feature_id(), None);
    }

    #[test]
    fn sketch_feature_produces_no_bodies() {
        use forge_sketch::{Sketch, SketchPlane};
        let mut doc = Document::new("Sketch Eval");
        let studio = doc.add_part_studio("Part Studio 1");
        let ps = doc.part_studio_mut(studio).unwrap();
        // A box (creates one body) plus a sketch (creates none).
        ps.add_box_feature(BoxParameters {
            size: [1.0, 2.0, 3.0],
            position: [0.0; 3],
        })
        .unwrap();
        ps.add_sketch_feature(Sketch::new(SketchPlane::Top));
        let mut kernel = TruckKernel::new();
        let eval = evaluate(&mut kernel, &doc).unwrap();
        // Only the box's body is evaluated; the sketch contributes no solid.
        assert_eq!(eval.bodies.len(), 1);
        let box_body = doc.part_studios[0].features[0].outputs[0];
        assert_eq!(eval.bodies[0].body_id, box_body);
    }

    #[test]
    fn sketch_only_document_evaluates_to_no_bodies() {
        use forge_sketch::{Sketch, SketchPlane};
        let mut doc = Document::new("Sketch Only");
        let studio = doc.add_part_studio("Part Studio 1");
        doc.part_studio_mut(studio)
            .unwrap()
            .add_sketch_feature(Sketch::new(SketchPlane::Top));
        let mut kernel = TruckKernel::new();
        let eval = evaluate(&mut kernel, &doc).unwrap();
        assert!(eval.bodies.is_empty());
    }
}
