//! Analytic acceptance tests for the Phase 0 demonstration slice
//! (`PHASE_0.md` AC-0.3, AC-0.4, AC-0.5, AC-0.8).
//!
//! All expected values are derived analytically; lengths in mm.

use forge_demo::{run_booleans, run_box, run_error_demo, run_extrude, run_tessellate};
use forge_kernel::{GeometryKernel, KernelErrorKind, Vector3};
use forge_kernel_truck::TruckKernel;

fn close(measured: f64, expected: f64) -> bool {
    (measured - expected).abs() <= 1e-6 * expected.abs().max(1.0)
}

/// AC-0.3: box 2×3×4 → V=24, A=52, 6 faces.
///
/// truck does not share edge topology across faces, so a box reports 24
/// edges (6 faces × 4) rather than OCCT's 12 — recorded in ADR-0003.
#[test]
fn box_analytic() {
    let mut k = TruckKernel::new();
    let demo = run_box(&mut k, Vector3::new(2.0, 3.0, 4.0)).unwrap();
    assert!(close(demo.volume, 24.0), "volume {} != 24", demo.volume);
    assert!(close(demo.area, 52.0), "area {} != 52", demo.area);
    assert_eq!(demo.faces, 6);
    assert_eq!(demo.edges, 24);
}

/// AC-0.4: 4×3 rectangle extruded 5 mm → V=60, A=2·12+14·5=94.
#[test]
fn extrude_analytic() {
    let mut k = TruckKernel::new();
    let demo = run_extrude(&mut k, 4.0, 3.0, 5.0).unwrap();
    assert!(close(demo.volume, 60.0), "volume {} != 60", demo.volume);
    assert!(close(demo.area, 94.0), "area {} != 94", demo.area);
}

/// AC-0.5: two overlapping 10³ boxes offset by 5 mm per axis:
/// union = 1000+1000−125 = 1875, difference = 875, intersection = 125.
#[test]
fn booleans_analytic() {
    let mut k = TruckKernel::new();
    let demo = run_booleans(&mut k, 10.0, 5.0).unwrap();
    assert!(
        close(demo.union_volume, 1875.0),
        "union {} != 1875",
        demo.union_volume
    );
    assert!(
        close(demo.difference_volume, 875.0),
        "difference {} != 875",
        demo.difference_volume
    );
    assert!(
        close(demo.intersection_volume, 125.0),
        "intersection {} != 125",
        demo.intersection_volume
    );
}

/// AC-0.8: invalid operations produce structured errors, never panics or
/// silent success.
#[test]
fn error_propagation_structured() {
    let mut k = TruckKernel::new();
    let errors = run_error_demo(&mut k);
    assert_eq!(
        errors.len(),
        5,
        "expected 5 structured errors, got {}",
        errors.len()
    );
    for e in &errors {
        assert_ne!(e.kind, KernelErrorKind::Internal);
        assert!(!e.context.is_empty());
    }
    assert!(errors
        .iter()
        .all(|e| e.kind == KernelErrorKind::InvalidInput));
}

/// Tessellated box mesh is valid and minimal for planar faces at 0.01 mm.
#[test]
fn tessellated_box_mesh() {
    let mut k = TruckKernel::new();
    let demo = run_box(&mut k, Vector3::new(2.0, 3.0, 4.0)).unwrap();
    let mesh = run_tessellate(&k, demo.handle, 0.01).unwrap();
    assert!(mesh.is_valid());
    assert_eq!(
        mesh.triangle_count(),
        12,
        "planar box should tessellate to 12 triangles"
    );
    assert_eq!(mesh.positions.len(), mesh.normals.len());
}

/// Facade handle errors are structured InvalidInput, not panics.
#[test]
fn unknown_handle_is_structured_error() {
    let k = TruckKernel::new();
    let err = k.volume(42).unwrap_err();
    assert_eq!(err.kind, KernelErrorKind::InvalidInput);
    assert!(err.context.contains("42"));
}
