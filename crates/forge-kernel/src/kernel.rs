//! The kernel facade trait and its value types.

/// Opaque handle to a solid stored inside a kernel implementation.
///
/// Handles are indices into the kernel's internal registry; they are valid
/// for the lifetime of that kernel instance and are stable across
/// operations (the registry is append-only).
pub type SolidHandle = u32;

/// A point in 3D space, millimeters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point3 {
    /// X coordinate (mm).
    pub x: f64,
    /// Y coordinate (mm).
    pub y: f64,
    /// Z coordinate (mm).
    pub z: f64,
}

impl Point3 {
    /// Creates a point from millimeter coordinates.
    pub fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    /// The origin (0, 0, 0).
    pub fn origin() -> Self {
        Self::new(0.0, 0.0, 0.0)
    }
}

/// A 3D vector, millimeters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vector3 {
    /// X component (mm).
    pub x: f64,
    /// Y component (mm).
    pub y: f64,
    /// Z component (mm).
    pub z: f64,
}

impl Vector3 {
    /// Creates a vector from millimeter components.
    pub fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    /// The zero vector.
    pub fn zero() -> Self {
        Self::new(0.0, 0.0, 0.0)
    }

    /// Euclidean length (mm).
    pub fn magnitude(&self) -> f64 {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }
}

/// The geometry-kernel interface.
///
/// Implementations ("adapters") wrap a concrete CAD kernel and own a
/// registry of solids addressed by [`SolidHandle`]. The rest of the engine
/// depends only on this trait, never on kernel types (AGENTS.md §3,
/// `GEOMETRY_KERNEL.md` §3).
///
/// All lengths are millimeters. All fallible operations return
/// [`KernelError`](crate::KernelError) with structured context; failures
/// must never be swallowed.
pub trait GeometryKernel {
    /// Short identifier of the backing kernel (for logs and diagnostics).
    fn name(&self) -> &'static str;

    /// Creates an axis-aligned box of the given size (mm), with one corner
    /// at the origin. Returns its handle.
    fn make_box(&mut self, size: Vector3) -> Result<SolidHandle, crate::KernelError>;

    /// Creates an axis-aligned cylinder (mm). The base circle lies in the
    /// XY plane centered at the origin; the axis is +Z; `height` extends
    /// along +Z. Returns its handle.
    fn make_cylinder(
        &mut self,
        radius: f64,
        height: f64,
    ) -> Result<SolidHandle, crate::KernelError>;

    /// Returns a handle to `solid` translated by `vector` (mm). The
    /// original solid is unaffected (the kernel registry is append-only).
    fn translate(
        &mut self,
        solid: SolidHandle,
        vector: Vector3,
    ) -> Result<SolidHandle, crate::KernelError>;

    /// Extrudes a planar polygon (mm) along `direction` into a solid.
    ///
    /// `points` describes the closed polygon boundary in order (the closing
    /// segment from the last point back to the first is implied). At least
    /// 3 points and a non-zero direction are required.
    fn extrude_polygon(
        &mut self,
        points: &[Point3],
        direction: Vector3,
    ) -> Result<SolidHandle, crate::KernelError>;

    /// Boolean union of two solids; returns a handle to the result.
    fn union(&mut self, a: SolidHandle, b: SolidHandle) -> Result<SolidHandle, crate::KernelError>;

    /// Boolean difference `a - b`; returns a handle to the result.
    fn difference(
        &mut self,
        a: SolidHandle,
        b: SolidHandle,
    ) -> Result<SolidHandle, crate::KernelError>;

    /// Boolean intersection of two solids; returns a handle to the result.
    fn intersection(
        &mut self,
        a: SolidHandle,
        b: SolidHandle,
    ) -> Result<SolidHandle, crate::KernelError>;

    /// Volume of a solid in mm³.
    fn volume(&self, solid: SolidHandle) -> Result<f64, crate::KernelError>;

    /// Surface area of a solid in mm².
    fn area(&self, solid: SolidHandle) -> Result<f64, crate::KernelError>;

    /// Tessellates a solid into a render mesh.
    ///
    /// `deflection` is the maximum chordal deviation (mm) of the linear
    /// tessellation tolerance.
    fn tessellate(
        &self,
        solid: SolidHandle,
        deflection: f64,
    ) -> Result<crate::Mesh, crate::KernelError>;

    /// Number of faces of a solid (topology count).
    fn face_count(&self, solid: SolidHandle) -> Result<usize, crate::KernelError>;

    /// Number of edges of a solid (topology count; kernel-dependent
    /// sharing semantics — see ADR-0003 for the active kernel's behavior).
    fn edge_count(&self, solid: SolidHandle) -> Result<usize, crate::KernelError>;

    /// Discretized edge segments of a solid for CAD display: a flat array
    /// `[x1, y1, z1, x2, y2, z2, ...]` of segment endpoints (mm).
    ///
    /// `samples_per_edge` is the number of polyline segments used for each
    /// curved edge (minimum 1; straight edges always produce exactly one
    /// segment). Duplicate segments are removed — the active kernel may
    /// not share edges between faces (ADR-0003), so raw edge iteration
    /// would repeat them.
    fn edge_segments(
        &self,
        solid: SolidHandle,
        samples_per_edge: usize,
    ) -> Result<Vec<f64>, crate::KernelError>;
}
