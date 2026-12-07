//! Phase 0 demonstration slice over the [`forge-kernel`] facade:
//! B-rep box creation, profile extrusion, booleans, tessellation, and
//! structured error propagation (`PHASE_0.md` §2.4).
//!
//! All lengths are millimeters; volumes mm³; areas mm².

use forge_kernel::{GeometryKernel, KernelError, Mesh, Point3, SolidHandle, Vector3};
use std::time::{Duration, Instant};

/// Result of the box demonstration with measured values.
#[derive(Debug, Clone)]
pub struct BoxDemo {
    /// Handle of the created box.
    pub handle: SolidHandle,
    /// Measured volume (mm³).
    pub volume: f64,
    /// Measured surface area (mm²).
    pub area: f64,
    /// Face count reported by the kernel.
    pub faces: usize,
    /// Edge count reported by the kernel (sharing semantics are
    /// kernel-dependent; see ADR-0003).
    pub edges: usize,
    /// Wall-clock time for creation + measurement.
    pub elapsed: Duration,
}

/// Result of the extrusion demonstration with measured values.
#[derive(Debug, Clone)]
pub struct ExtrudeDemo {
    /// Handle of the extruded solid.
    pub handle: SolidHandle,
    /// Measured volume (mm³).
    pub volume: f64,
    /// Measured surface area (mm²).
    pub area: f64,
    /// Wall-clock time for extrusion + measurement.
    pub elapsed: Duration,
}

/// Result of the boolean demonstration with measured values.
#[derive(Debug, Clone)]
pub struct BooleanDemo {
    /// Handle of the first input box.
    pub a: SolidHandle,
    /// Handle of the second input box.
    pub b: SolidHandle,
    /// Union handle.
    pub union: SolidHandle,
    /// Difference (a − b) handle.
    pub difference: SolidHandle,
    /// Intersection handle.
    pub intersection: SolidHandle,
    /// Measured union volume (mm³).
    pub union_volume: f64,
    /// Measured difference volume (mm³).
    pub difference_volume: f64,
    /// Measured intersection volume (mm³).
    pub intersection_volume: f64,
    /// Wall-clock time for the three boolean operations.
    pub elapsed: Duration,
}

/// Creates a box of the given size and measures it.
pub fn run_box(kernel: &mut dyn GeometryKernel, size: Vector3) -> Result<BoxDemo, KernelError> {
    let t0 = Instant::now();
    let handle = kernel.make_box(size)?;
    let volume = kernel.volume(handle)?;
    let area = kernel.area(handle)?;
    let faces = kernel.face_count(handle)?;
    let edges = kernel.edge_count(handle)?;
    Ok(BoxDemo {
        handle,
        volume,
        area,
        faces,
        edges,
        elapsed: t0.elapsed(),
    })
}

/// Extrudes a rectangle `w × h` in the XY plane (corner at origin) along
/// +Z by `depth`, then measures the result.
pub fn run_extrude(
    kernel: &mut dyn GeometryKernel,
    w: f64,
    h: f64,
    depth: f64,
) -> Result<ExtrudeDemo, KernelError> {
    let t0 = Instant::now();
    let points = [
        Point3::new(0.0, 0.0, 0.0),
        Point3::new(w, 0.0, 0.0),
        Point3::new(w, h, 0.0),
        Point3::new(0.0, h, 0.0),
    ];
    let handle = kernel.extrude_polygon(&points, Vector3::new(0.0, 0.0, depth))?;
    let volume = kernel.volume(handle)?;
    let area = kernel.area(handle)?;
    Ok(ExtrudeDemo {
        handle,
        volume,
        area,
        elapsed: t0.elapsed(),
    })
}

/// Creates two overlapping `size`³ boxes (second offset by `offset` along
/// each axis) and runs union, difference, and intersection on them.
pub fn run_booleans(
    kernel: &mut dyn GeometryKernel,
    size: f64,
    offset: f64,
) -> Result<BooleanDemo, KernelError> {
    let t0 = Instant::now();
    let a = kernel.make_box(Vector3::new(size, size, size))?;
    let b = make_offset_box(kernel, size, offset)?;
    let union = kernel.union(a, b)?;
    let difference = kernel.difference(a, b)?;
    let intersection = kernel.intersection(a, b)?;
    let union_volume = kernel.volume(union)?;
    let difference_volume = kernel.volume(difference)?;
    let intersection_volume = kernel.volume(intersection)?;
    Ok(BooleanDemo {
        a,
        b,
        union,
        difference,
        intersection,
        union_volume,
        difference_volume,
        intersection_volume,
        elapsed: t0.elapsed(),
    })
}

fn make_offset_box(
    kernel: &mut dyn GeometryKernel,
    size: f64,
    offset: f64,
) -> Result<SolidHandle, KernelError> {
    // The facade has no translate op in Phase 0; build the offset box by
    // extruding a rectangle placed at (offset, offset, offset) — equivalent
    // shape. The profile must not be coplanar with the base box's bottom
    // face: truck-shapeops booleans fail on coplanar overlapping faces
    // (see ADR-0003 and KNOWN_LIMITATIONS.md).
    let points = [
        Point3::new(offset, offset, offset),
        Point3::new(offset + size, offset, offset),
        Point3::new(offset + size, offset + size, offset),
        Point3::new(offset, offset + size, offset),
    ];
    kernel.extrude_polygon(&points, Vector3::new(0.0, 0.0, size))
}

/// Triggers a set of invalid operations and returns the structured errors
/// they produce (PHASE_0.md §2.4.5 — error propagation demonstration).
pub fn run_error_demo(kernel: &mut dyn GeometryKernel) -> Vec<KernelError> {
    let mut errors = Vec::new();

    let bad = kernel.make_box(Vector3::new(-1.0, 2.0, 3.0));
    if let Err(e) = bad {
        errors.push(e);
    }

    let two_points = [Point3::origin(), Point3::new(1.0, 0.0, 0.0)];
    if let Err(e) = kernel.extrude_polygon(&two_points, Vector3::new(0.0, 0.0, 1.0)) {
        errors.push(e);
    }

    if let Err(e) = kernel.extrude_polygon(
        &[
            Point3::origin(),
            Point3::new(1.0, 0.0, 0.0),
            Point3::new(0.0, 1.0, 0.0),
        ],
        Vector3::zero(),
    ) {
        errors.push(e);
    }

    if let Err(e) = kernel.volume(9999) {
        errors.push(e);
    }

    if let Err(e) = kernel.tessellate(0, f64::NAN) {
        errors.push(e);
    }

    errors
}

/// Tessellates a solid with the given deflection (mm).
pub fn run_tessellate(
    kernel: &dyn GeometryKernel,
    handle: SolidHandle,
    deflection: f64,
) -> Result<Mesh, KernelError> {
    kernel.tessellate(handle, deflection)
}
