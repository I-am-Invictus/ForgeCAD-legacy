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
use truck_modeling::{
    BoundedCurve, Curve, ParametricCurve, Point3 as TruckPoint3, Solid, Vector3 as TruckVector3,
    Wire,
};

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

    fn make_cylinder(&mut self, radius: f64, height: f64) -> Result<SolidHandle, KernelError> {
        if !radius.is_finite() || radius <= 0.0 {
            return Err(KernelError::invalid_input(format!(
                "make_cylinder: radius must be positive and finite, got {radius}"
            )));
        }
        if !height.is_finite() || height <= 0.0 {
            return Err(KernelError::invalid_input(format!(
                "make_cylinder: height must be positive and finite, got {height}"
            )));
        }
        // Full circle = two semicircular arcs. truck represents circles
        // as exact rational NURBS curves (circle_arc_by_three_points), so
        // this is a genuine kernel circle, not a polygonal approximation.
        // Shared Vertex instances keep the wire continuous (NotClosedWire).
        let v0 = builder::vertex(TruckPoint3::new(radius, 0.0, 0.0));
        let v1 = builder::vertex(TruckPoint3::new(-radius, 0.0, 0.0));
        let arc_top = builder::circle_arc(&v0, &v1, TruckPoint3::new(0.0, radius, 0.0));
        let arc_bottom = builder::circle_arc(&v1, &v0, TruckPoint3::new(0.0, -radius, 0.0));
        let wire: Wire = vec![arc_top, arc_bottom].into_iter().collect();
        let face = builder::try_attach_plane(std::slice::from_ref(&wire)).map_err(|e| {
            KernelError::operation_failed(format!(
                "make_cylinder: cannot attach planar face: {e:?}"
            ))
        })?;
        let solid = builder::tsweep(&face, TruckVector3::new(0.0, 0.0, height));
        Ok(self.push(solid))
    }

    fn translate(
        &mut self,
        solid: SolidHandle,
        vector: Vector3,
    ) -> Result<SolidHandle, KernelError> {
        if !vector.x.is_finite() || !vector.y.is_finite() || !vector.z.is_finite() {
            return Err(KernelError::invalid_input(format!(
                "translate: vector must be finite, got ({}, {}, {})",
                vector.x, vector.y, vector.z
            )));
        }
        let s = self.get(solid, "translate")?.clone();
        let moved = builder::translated(&s, TruckVector3::new(vector.x, vector.y, vector.z));
        Ok(self.push(moved))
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

    fn edge_segments(
        &self,
        solid: SolidHandle,
        samples_per_edge: usize,
    ) -> Result<Vec<f64>, KernelError> {
        if samples_per_edge == 0 {
            return Err(KernelError::invalid_input(
                "edge_segments: samples_per_edge must be at least 1".to_string(),
            ));
        }
        let s = self.get(solid, "edge_segments")?.clone();
        // Curve sampling could in principle panic on unexpected topology;
        // catch at the boundary like the Boolean ops so a panic can never
        // cross the WASM boundary (AGENTS.md §4).
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            collect_edge_segments(&s, samples_per_edge)
        }));
        result.map_err(|_| {
            KernelError::operation_failed(
                "edge_segments: kernel panic while sampling edges".to_string(),
            )
        })
    }
}

/// Quantization grid (per mm) used to collapse duplicate edge segments:
/// truck does not share edges between faces (ADR-0003), so the same
/// geometric edge can appear once per adjacent face.
const EDGE_DEDUPE_QUANT: f64 = 1.0e6; // 1e-6 mm grid

/// Discretizes every edge of `solid` into polyline segments, deduplicating
/// segments whose quantized endpoints match. Straight edges emit exactly
/// one segment; curved edges emit `samples_per_edge` segments.
fn collect_edge_segments(solid: &Solid, samples_per_edge: usize) -> Vec<f64> {
    let mut seen: std::collections::HashSet<[i64; 6]> = std::collections::HashSet::new();
    let mut out: Vec<f64> = Vec::new();
    for edge in solid.edge_iter() {
        let curve = edge.oriented_curve();
        let is_line = matches!(curve, Curve::Line(_));
        let n = if is_line { 1 } else { samples_per_edge };
        let (t0, t1) = curve.range_tuple();
        let mut prev: Option<TruckPoint3> = None;
        for i in 0..=n {
            let t = t0 + (t1 - t0) * (i as f64 / n as f64);
            let p = curve.subs(t);
            if let Some(q) = prev {
                let key = segment_key(q, p);
                if seen.insert(key) {
                    out.extend_from_slice(&[q.x, q.y, q.z, p.x, p.y, p.z]);
                }
            }
            prev = Some(p);
        }
    }
    out
}

/// Order-independent quantized key for a segment (endpoints sorted so a
/// segment and its reverse collapse to the same key).
fn segment_key(a: TruckPoint3, b: TruckPoint3) -> [i64; 6] {
    let q = |p: TruckPoint3| {
        [
            (p.x * EDGE_DEDUPE_QUANT).round() as i64,
            (p.y * EDGE_DEDUPE_QUANT).round() as i64,
            (p.z * EDGE_DEDUPE_QUANT).round() as i64,
        ]
    };
    let (ka, kb) = (q(a), q(b));
    if ka <= kb {
        [ka[0], ka[1], ka[2], kb[0], kb[1], kb[2]]
    } else {
        [kb[0], kb[1], kb[2], ka[0], ka[1], ka[2]]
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

    /// A kernel cylinder of radius r and height h must have volume πr²h
    /// (tessellation-derived; exact for the planar caps, convergent for
    /// the NURBS side — tolerance reflects the 0.01 mm default
    /// deflection, ADR-0003 measurement policy).
    #[test]
    fn cylinder_volume_is_analytic() {
        let mut k = TruckKernel::new();
        let r = 5.0;
        let h = 12.0;
        let c = k.make_cylinder(r, h).unwrap();
        let volume = k.volume(c).unwrap();
        let analytic = std::f64::consts::PI * r * r * h;
        // Side-surface tessellation at 0.01 mm deflection underestimates
        // slightly; 0.5% is a generous bound for r=5, h=12.
        assert!(
            (volume - analytic).abs() / analytic < 5e-3,
            "cylinder volume {volume} deviates from analytic {analytic}"
        );
        // Area: 2 caps + side. Side area converges from below as well.
        let area = k.area(c).unwrap();
        let analytic_area = 2.0 * std::f64::consts::PI * r * r + 2.0 * std::f64::consts::PI * r * h;
        assert!(
            (area - analytic_area).abs() / analytic_area < 5e-3,
            "cylinder area {area} deviates from analytic {analytic_area}"
        );
        // Topology: the circle is two NURBS arcs, so the sweep produces
        // two side halves + two caps = 4 faces.
        assert_eq!(k.face_count(c).unwrap(), 4);
        assert!(k.edge_count(c).unwrap() >= 4);
    }

    #[test]
    fn cylinder_rejects_bad_parameters() {
        let mut k = TruckKernel::new();
        assert_eq!(
            k.make_cylinder(0.0, 1.0).unwrap_err().kind,
            KernelErrorKind::InvalidInput
        );
        assert_eq!(
            k.make_cylinder(-1.0, 1.0).unwrap_err().kind,
            KernelErrorKind::InvalidInput
        );
        assert_eq!(
            k.make_cylinder(1.0, f64::NAN).unwrap_err().kind,
            KernelErrorKind::InvalidInput
        );
        assert_eq!(
            k.make_cylinder(1.0, 0.0).unwrap_err().kind,
            KernelErrorKind::InvalidInput
        );
    }

    /// translate must move the solid (volume/area preserved, position
    /// changed) and leave the original handle untouched.
    #[test]
    fn translate_preserves_shape_and_original() {
        let mut k = TruckKernel::new();
        let b = k.make_box(Vector3::new(2.0, 3.0, 4.0)).unwrap();
        let moved = k.translate(b, Vector3::new(10.0, 20.0, 30.0)).unwrap();
        assert_ne!(moved, b);
        let v_orig = k.volume(b).unwrap();
        let v_moved = k.volume(moved).unwrap();
        assert!((v_orig - 24.0).abs() < 1e-6);
        assert!((v_moved - 24.0).abs() < 1e-6);
        // Edge segments of the translated box must sit at the new position.
        let segs = k.edge_segments(moved, 1).unwrap();
        let min_x = segs
            .as_chunks::<6>()
            .0
            .iter()
            .flat_map(|s| [s[0], s[3]])
            .fold(f64::INFINITY, f64::min);
        assert!(
            (min_x - 10.0).abs() < 1e-6,
            "translated box min x should be 10, got {min_x}"
        );
        // The original box still starts at the origin.
        let segs_orig = k.edge_segments(b, 1).unwrap();
        let min_x_orig = segs_orig
            .as_chunks::<6>()
            .0
            .iter()
            .flat_map(|s| [s[0], s[3]])
            .fold(f64::INFINITY, f64::min);
        assert!(min_x_orig.abs() < 1e-6);
    }

    #[test]
    fn translate_rejects_non_finite_vector() {
        let mut k = TruckKernel::new();
        let b = k.make_box(Vector3::new(1.0, 1.0, 1.0)).unwrap();
        let err = k
            .translate(b, Vector3::new(f64::NAN, 0.0, 0.0))
            .unwrap_err();
        assert_eq!(err.kind, KernelErrorKind::InvalidInput);
    }

    /// A box must yield exactly 12 deduplicated edge segments (truck
    /// reports 24 unshared per-face edges; the facade dedupes, ADR-0003).
    #[test]
    fn box_edge_segments_are_deduplicated() {
        let mut k = TruckKernel::new();
        let b = k.make_box(Vector3::new(2.0, 3.0, 4.0)).unwrap();
        let segs = k.edge_segments(b, 8).unwrap();
        assert_eq!(segs.len() / 6, 12, "box must have 12 unique edges");
        // Every segment endpoint must be a box corner coordinate.
        for s in segs.as_chunks::<6>().0 {
            for c in [s[0], s[1], s[2], s[3], s[4], s[5]] {
                let ok = [0.0, 2.0, 3.0, 4.0].iter().any(|v| (c - v).abs() < 1e-9);
                assert!(ok, "segment endpoint {c} is not a box coordinate");
            }
        }
    }

    /// Cylinder curved edges are discretized into the requested number of
    /// segments; straight edges stay single segments.
    #[test]
    fn cylinder_edge_segments_respect_samples() {
        let mut k = TruckKernel::new();
        let c = k.make_cylinder(5.0, 10.0).unwrap();
        let samples = 16;
        let segs = k.edge_segments(c, samples).unwrap();
        // Topology: each cap circle is 2 arcs (4 arc edges total after
        // dedup of cap/side duplicates) + 2 vertical seam lines.
        // Each curved edge contributes `samples` segments.
        assert_eq!(segs.len() % 6, 0);
        let n = segs.len() / 6;
        assert!(
            n >= 4 * samples,
            "expected >= {} curved segments, got {n}",
            4 * samples
        );
        assert!(n <= 4 * samples + 4, "unexpected segment count {n}");
        assert_eq!(
            k.edge_segments(c, 0).unwrap_err().kind,
            KernelErrorKind::InvalidInput
        );
    }
}
