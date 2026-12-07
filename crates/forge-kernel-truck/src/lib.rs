//! Adapter implementing the [`forge-kernel`] facade on top of the
//! `truck` B-rep kernel (truck-modeling / truck-topology / truck-shapeops /
//! truck-meshalgo).
//!
//! Kernel-specific types never leave this crate (AGENTS.md §3,
//! `GEOMETRY_KERNEL.md` §3).
//!
//! # Measurement policy
//!
//! truck exposes no exact mass-properties API (see ADR-0003). Volume and
//! area are therefore computed by the divergence theorem / triangle-area
//! sum over the tessellated boundary. For planar-faced solids this is
//! exact; for curved faces it carries the tessellation deflection error.
//!
//! # Boolean difference
//!
//! truck-shapeops provides only `and`/`or`. Difference is computed as
//! `and(a, not(b))` using orientation inversion, verified exact for the
//! Phase 0 analytic corpus (ADR-0003).
//!
//! # Boolean limitations (measured)
//!
//! truck-shapeops fails on degenerate relative placements:
//!
//! - **Coplanar overlapping faces** (e.g. two boxes sharing a bottom
//!   plane) return `None` at every tolerance tried (1e-4 … 0.1).
//! - **Coincident/identical solids** can panic inside truck-topology
//!   ("This wire is not simple").
//!
//! Panics are caught at this boundary and converted to structured
//! [`KernelError`]s so they can never crash the WASM module or escape as
//! panics (AGENTS.md §4). Non-degenerate transversal overlaps are exact
//! for planar-faced solids. Recorded in ADR-0003 and KNOWN_LIMITATIONS.md.
//!
//! # Units
//!
//! Millimeters throughout, per `ENGINEERING_STANDARDS.md` §6.

use forge_kernel::{GeometryKernel, KernelError, Mesh, Point3, SolidHandle, Vector3};
use truck_meshalgo::prelude::*;
use truck_modeling::builder;
use truck_modeling::{Point3 as TruckPoint3, Solid, Vector3 as TruckVector3, Wire};

/// Fuzzy tolerance (mm) passed to truck boolean operations.
/// Recorded per `GEOMETRY_KERNEL.md` §4; see ADR-0003.
const BOOLEAN_TOLERANCE: f64 = 1e-4;

/// Default linear tessellation deflection (mm) used by `volume`/`area`.
const DEFAULT_DEFLECTION: f64 = 0.01;

/// truck-backed kernel implementation.
#[derive(Debug, Default)]
pub struct TruckKernel {
    solids: Vec<Solid>,
}

impl TruckKernel {
    /// Creates an empty kernel (no solids).
    pub fn new() -> Self {
        Self::default()
    }

    fn push(&mut self, solid: Solid) -> SolidHandle {
        let handle = self.solids.len() as u32;
        self.solids.push(solid);
        handle
    }

    fn get(&self, handle: SolidHandle, op: &str) -> Result<&Solid, KernelError> {
        self.solids.get(handle as usize).ok_or_else(|| {
            KernelError::invalid_input(format!("{op}: unknown solid handle {handle}"))
        })
    }

    fn boolean(
        &mut self,
        op: &str,
        a: SolidHandle,
        b: SolidHandle,
        combine: impl Fn(&Solid, &Solid) -> Option<Solid>,
    ) -> Result<SolidHandle, KernelError> {
        let sa = self.get(a, op)?.clone();
        let sb = self.get(b, op)?.clone();
        // truck-shapeops can panic on degenerate input (coincident faces);
        // catch at the boundary and surface as a structured error so a
        // panic can never cross the WASM boundary (AGENTS.md §4).
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| combine(&sa, &sb)));
        match result {
            Ok(Some(solid)) => Ok(self.push(solid)),
            Ok(None) => Err(KernelError::operation_failed(format!(
                "{op} did not converge for handles ({a}, {b}) at tolerance {BOOLEAN_TOLERANCE}"
            ))),
            Err(_) => Err(KernelError::operation_failed(format!(
                "{op} for handles ({a}, {b}) triggered a kernel panic; \
                 degenerate placements (coplanar or coincident faces) are \
                 not supported by truck-shapeops"
            ))),
        }
    }

    fn tessellated(
        &self,
        handle: SolidHandle,
        deflection: f64,
        op: &str,
    ) -> Result<truck_polymesh::PolygonMesh, KernelError> {
        let solid = self.get(handle, op)?;
        if deflection <= 0.0 || !deflection.is_finite() {
            return Err(KernelError::invalid_input(format!(
                "{op}: deflection must be a positive finite number, got {deflection}"
            )));
        }
        Ok(solid.triangulation(deflection).to_polygon())
    }
}

fn to_truck_point(p: &Point3) -> TruckPoint3 {
    TruckPoint3::new(p.x, p.y, p.z)
}

fn to_truck_vector(v: &Vector3) -> TruckVector3 {
    TruckVector3::new(v.x, v.y, v.z)
}

fn to_facade_point(p: &TruckPoint3) -> [f32; 3] {
    [p.x as f32, p.y as f32, p.z as f32]
}

fn to_facade_vector(v: &TruckVector3) -> [f32; 3] {
    [v.x as f32, v.y as f32, v.z as f32]
}

/// Divergence-theorem volume (mm³) and triangle-area sum (mm²) over a
/// closed polygon mesh. Exact for planar-faced solids.
fn mesh_measure(poly: &truck_polymesh::PolygonMesh) -> (f64, f64) {
    let pos = poly.positions();
    let mut volume = 0.0f64;
    let mut area = 0.0f64;
    for face in poly.face_iter() {
        for tri in face.as_chunks::<3>().0 {
            let a = pos[tri[0].pos];
            let b = pos[tri[1].pos];
            let c = pos[tri[2].pos];
            let av = TruckVector3::new(a.x, a.y, a.z);
            let bv = TruckVector3::new(b.x, b.y, b.z);
            let cv = TruckVector3::new(c.x, c.y, c.z);
            volume += av.dot(bv.cross(cv)) / 6.0;
            let ab = bv - av;
            let ac = cv - av;
            area += ab.cross(ac).magnitude() / 2.0;
        }
    }
    (volume.abs(), area)
}

impl GeometryKernel for TruckKernel {
    fn name(&self) -> &'static str {
        "truck"
    }

    fn make_box(&mut self, size: Vector3) -> Result<SolidHandle, KernelError> {
        if !(size.x > 0.0 && size.y > 0.0 && size.z > 0.0) {
            return Err(KernelError::invalid_input(format!(
                "make_box: all dimensions must be positive, got ({}, {}, {})",
                size.x, size.y, size.z
            )));
        }
        let v = builder::vertex(TruckPoint3::origin());
        let e = builder::tsweep(&v, TruckVector3::new(size.x, 0.0, 0.0));
        let f = builder::tsweep(&e, TruckVector3::new(0.0, size.y, 0.0));
        let g = builder::tsweep(&f, TruckVector3::new(0.0, 0.0, size.z));
        Ok(self.push(g))
    }

    fn extrude_polygon(
        &mut self,
        points: &[Point3],
        direction: Vector3,
    ) -> Result<SolidHandle, KernelError> {
        if points.len() < 3 {
            return Err(KernelError::invalid_input(format!(
                "extrude_polygon: need at least 3 points, got {}",
                points.len()
            )));
        }
        if direction.magnitude() <= 0.0 {
            return Err(KernelError::invalid_input(
                "extrude_polygon: direction must be non-zero".to_string(),
            ));
        }
        // truck vertices are Arc-identity-based: corners must be shared
        // Vertex instances across adjacent edges or the wire is not
        // continuous (NotClosedWire).
        let verts: Vec<_> = points
            .iter()
            .map(|p| builder::vertex(to_truck_point(p)))
            .collect();
        let wire: Wire = (0..points.len())
            .map(|i| builder::line(&verts[i], &verts[(i + 1) % points.len()]))
            .collect();
        let face = builder::try_attach_plane(std::slice::from_ref(&wire)).map_err(|e| {
            KernelError::operation_failed(format!(
                "extrude_polygon: cannot attach planar face: {e:?}"
            ))
        })?;
        let solid = builder::tsweep(&face, to_truck_vector(&direction));
        Ok(self.push(solid))
    }

    fn union(&mut self, a: SolidHandle, b: SolidHandle) -> Result<SolidHandle, KernelError> {
        self.boolean("union", a, b, |x, y| {
            truck_shapeops::or(x, y, BOOLEAN_TOLERANCE)
        })
    }

    fn difference(&mut self, a: SolidHandle, b: SolidHandle) -> Result<SolidHandle, KernelError> {
        self.boolean("difference", a, b, |x, y| {
            let mut y_complement = y.clone();
            y_complement.not();
            truck_shapeops::and(x, &y_complement, BOOLEAN_TOLERANCE)
        })
    }

    fn intersection(&mut self, a: SolidHandle, b: SolidHandle) -> Result<SolidHandle, KernelError> {
        self.boolean("intersection", a, b, |x, y| {
            truck_shapeops::and(x, y, BOOLEAN_TOLERANCE)
        })
    }

    fn volume(&self, solid: SolidHandle) -> Result<f64, KernelError> {
        let poly = self.tessellated(solid, DEFAULT_DEFLECTION, "volume")?;
        Ok(mesh_measure(&poly).0)
    }

    fn area(&self, solid: SolidHandle) -> Result<f64, KernelError> {
        let poly = self.tessellated(solid, DEFAULT_DEFLECTION, "area")?;
        Ok(mesh_measure(&poly).1)
    }

    fn tessellate(&self, solid: SolidHandle, deflection: f64) -> Result<Mesh, KernelError> {
        let poly = self.tessellated(solid, deflection, "tessellate")?;
        let positions = poly.positions().iter().map(to_facade_point).collect();
        let normals = poly.normals().iter().map(to_facade_vector).collect();
        let mut indices = Vec::new();
        for face in poly.face_iter() {
            for tri in face.as_chunks::<3>().0 {
                indices.push(tri[0].pos as u32);
                indices.push(tri[1].pos as u32);
                indices.push(tri[2].pos as u32);
            }
        }
        let mesh = Mesh {
            positions,
            normals,
            indices,
        };
        if !mesh.is_valid() {
            return Err(KernelError::meshing(
                "tessellate: kernel produced an internally inconsistent mesh".to_string(),
            ));
        }
        Ok(mesh)
    }

    fn face_count(&self, solid: SolidHandle) -> Result<usize, KernelError> {
        Ok(self.get(solid, "face_count")?.face_iter().count())
    }

    fn edge_count(&self, solid: SolidHandle) -> Result<usize, KernelError> {
        Ok(self.get(solid, "edge_count")?.edge_iter().count())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use forge_kernel::KernelErrorKind;

    #[test]
    fn empty_kernel_rejects_unknown_handles() {
        let k = TruckKernel::new();
        let err = k.volume(7).unwrap_err();
        assert_eq!(err.kind, KernelErrorKind::InvalidInput);
    }

    #[test]
    fn box_rejects_non_positive_size() {
        let mut k = TruckKernel::new();
        let err = k.make_box(Vector3::new(0.0, 2.0, 3.0)).unwrap_err();
        assert_eq!(err.kind, KernelErrorKind::InvalidInput);
    }

    /// Coplanar overlapping faces make truck-shapeops return None; the
    /// adapter must surface this as a structured error, not a panic or a
    /// silent success (measured: None at every tolerance 1e-4 … 0.1).
    #[test]
    fn coplanar_union_is_structured_error() {
        let mut k = TruckKernel::new();
        let a = k.make_box(Vector3::new(10.0, 10.0, 10.0)).unwrap();
        let pts = [
            Point3::new(5.0, 5.0, 0.0),
            Point3::new(15.0, 5.0, 0.0),
            Point3::new(15.0, 15.0, 0.0),
            Point3::new(5.0, 15.0, 0.0),
        ];
        let b = k
            .extrude_polygon(&pts, Vector3::new(0.0, 0.0, 10.0))
            .unwrap();
        let err = k.union(a, b).unwrap_err();
        assert_eq!(err.kind, KernelErrorKind::OperationFailed);
    }

    /// Coincident identical solids can panic inside truck-topology; the
    /// adapter must convert the panic into a structured error so it can
    /// never cross the WASM boundary.
    #[test]
    fn coincident_union_panic_is_structured_error() {
        let mut k = TruckKernel::new();
        let a = k.make_box(Vector3::new(10.0, 10.0, 10.0)).unwrap();
        let pts = [
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(10.0, 0.0, 0.0),
            Point3::new(10.0, 10.0, 0.0),
            Point3::new(0.0, 10.0, 0.0),
        ];
        let b = k
            .extrude_polygon(&pts, Vector3::new(0.0, 0.0, 10.0))
            .unwrap();
        let err = k.union(a, b).unwrap_err();
        assert_eq!(err.kind, KernelErrorKind::OperationFailed);
    }
}
