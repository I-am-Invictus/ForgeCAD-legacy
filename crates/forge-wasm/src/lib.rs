//! wasm-bindgen bindings exposing the [`forge_kernel`] facade to the
//! browser demo (Phase 0 vertical slice, `PHASE_0.md` §2.4).
//!
//! Kernel-specific types never cross the boundary. Every fallible
//! operation returns a `Result`; errors surface to JavaScript as strings
//! of the form `[kind] context` (AGENTS.md §4: failures are propagated
//! and surfaced, never swallowed).
//!
//! Lengths are millimeters, per `ENGINEERING_STANDARDS.md` §6.

use forge_kernel::{GeometryKernel, KernelError, Point3, Vector3};
use forge_kernel_truck::TruckKernel;
use wasm_bindgen::prelude::*;

/// Converts a structured [`KernelError`] into a JavaScript error value.
fn to_js(err: KernelError) -> JsValue {
    JsValue::from_str(&err.to_string())
}

/// A triangle mesh handed to JavaScript.
///
/// `positions()` / `normals()` are flat XYZ arrays (Float32Array in JS);
/// `indices()` is a flat triangle-index array (Uint32Array in JS).
#[wasm_bindgen]
pub struct TriMesh {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    indices: Vec<u32>,
}

/// Flattens XYZ triples into a single f32 run for typed-array export.
fn flatten(triples: &[[f32; 3]]) -> Vec<f32> {
    triples.iter().flat_map(|t| [t[0], t[1], t[2]]).collect()
}

#[wasm_bindgen]
impl TriMesh {
    /// Flat vertex positions, three f32 per vertex.
    pub fn positions(&self) -> Vec<f32> {
        flatten(&self.positions)
    }

    /// Flat vertex normals, three f32 per vertex (may be empty).
    pub fn normals(&self) -> Vec<f32> {
        flatten(&self.normals)
    }

    /// Flat triangle indices, three u32 per triangle.
    pub fn indices(&self) -> Vec<u32> {
        self.indices.clone()
    }

    /// Number of triangles.
    pub fn triangle_count(&self) -> usize {
        self.indices.len() / 3
    }
}

/// The browser-facing kernel handle.
///
/// Solid handles returned by the construction/boolean methods are opaque
/// `u32` identifiers valid for the lifetime of this kernel instance.
#[wasm_bindgen]
pub struct WasmKernel {
    inner: TruckKernel,
}

#[wasm_bindgen]
impl WasmKernel {
    /// Creates an empty kernel instance.
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self {
            inner: TruckKernel::new(),
        }
    }

    /// Name of the underlying geometry kernel (e.g. `truck`).
    pub fn kernel_name(&self) -> String {
        self.inner.name().to_string()
    }

    /// Creates an axis-aligned box anchored at the origin with the given
    /// positive dimensions (mm). Returns a solid handle.
    pub fn make_box(&mut self, sx: f64, sy: f64, sz: f64) -> Result<u32, JsValue> {
        self.inner.make_box(Vector3::new(sx, sy, sz)).map_err(to_js)
    }

    /// Extrudes a planar polygon along `direction` (mm).
    ///
    /// `coords` is a flat XYZ array whose length must be a multiple of 3
    /// and describe at least three points; the polygon is closed
    /// implicitly. Returns a solid handle.
    pub fn extrude_polygon(
        &mut self,
        coords: &[f64],
        dx: f64,
        dy: f64,
        dz: f64,
    ) -> Result<u32, JsValue> {
        let (groups, rest) = coords.as_chunks::<3>();
        if !rest.is_empty() {
            return Err(to_js(KernelError::invalid_input(format!(
                "extrude_polygon: coords length {} is not a multiple of 3",
                coords.len()
            ))));
        }
        let points: Vec<Point3> = groups
            .iter()
            .map(|c| Point3::new(c[0], c[1], c[2]))
            .collect();
        self.inner
            .extrude_polygon(&points, Vector3::new(dx, dy, dz))
            .map_err(to_js)
    }

    /// Union of two solids (mm³ semantics). Returns the result handle.
    pub fn union(&mut self, a: u32, b: u32) -> Result<u32, JsValue> {
        self.inner.union(a, b).map_err(to_js)
    }

    /// Set difference `a − b`. Returns the result handle.
    pub fn difference(&mut self, a: u32, b: u32) -> Result<u32, JsValue> {
        self.inner.difference(a, b).map_err(to_js)
    }

    /// Intersection of two solids. Returns the result handle.
    pub fn intersection(&mut self, a: u32, b: u32) -> Result<u32, JsValue> {
        self.inner.intersection(a, b).map_err(to_js)
    }

    /// Volume of a solid in mm³ (tessellation-based; exact for
    /// planar-faced solids, see ADR-0003).
    pub fn volume(&self, handle: u32) -> Result<f64, JsValue> {
        self.inner.volume(handle).map_err(to_js)
    }

    /// Surface area of a solid in mm² (tessellation-based).
    pub fn area(&self, handle: u32) -> Result<f64, JsValue> {
        self.inner.area(handle).map_err(to_js)
    }

    /// Face (B-rep surface) count of a solid.
    pub fn face_count(&self, handle: u32) -> Result<usize, JsValue> {
        self.inner.face_count(handle).map_err(to_js)
    }

    /// Edge count of a solid (sharing semantics are kernel-dependent;
    /// truck reports unshared per-face edges, see ADR-0003).
    pub fn edge_count(&self, handle: u32) -> Result<usize, JsValue> {
        self.inner.edge_count(handle).map_err(to_js)
    }

    /// Tessellates a solid at the given linear deflection (mm) and
    /// returns the render mesh.
    pub fn tessellate(&self, handle: u32, deflection: f64) -> Result<TriMesh, JsValue> {
        self.inner
            .tessellate(handle, deflection)
            .map_err(to_js)
            .map(|m| TriMesh {
                positions: m.positions,
                normals: m.normals,
                indices: m.indices,
            })
    }
}

impl Default for WasmKernel {
    fn default() -> Self {
        Self::new()
    }
}
