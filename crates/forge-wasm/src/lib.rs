//! wasm-bindgen bindings: the Phase 0 kernel demo surface (`WasmKernel`)
//! plus the Phase 1 document **Engine** command API.
//!
//! # Boundary contract (SYSTEM_OVERVIEW §4)
//!
//! - JS never calls kernel types directly; it calls a small command API.
//! - All cross-boundary data is plain (numbers, strings, typed arrays,
//!   JSON).
//! - Errors cross as structured JS error objects carrying machine-readable
//!   `kind` and human-readable `context` (plus the conventional
//!   `message` string `[kind] context`).
//! - Meshes cross as flat typed arrays (positions/normals/indices) with a
//!   documented layout.
//!
//! The [`Engine`] owns the document, the geometry kernel, and the current
//! body→handle evaluation. Every mutating command re-evaluates the
//! document histories and returns the fresh document snapshot as JSON;
//! the UI renders from that snapshot and holds no model truth.
//!
//! Lengths are millimeters, per `ENGINEERING_STANDARDS.md` §6.

use std::collections::HashMap;

use forge_doc::{
    load as load_document, save as save_document, BodyId, BoxParameters, CylinderParameters,
    Document, FeatureId, PartStudioId, SUPPORTED_FORMAT_VERSION,
};
use forge_features::{evaluate, FeatureError};
use forge_kernel::{GeometryKernel, KernelError, SolidHandle};
use forge_kernel_truck::TruckKernel;
use serde::Serialize;
use wasm_bindgen::prelude::*;

/// Number of polyline segments used per curved edge by [`Engine::body_edges`].
const EDGE_SAMPLES_PER_EDGE: usize = 24;

/// Application version recorded in saved documents (forensics, ADR-0004).
const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

// ---------------------------------------------------------------------------
// Structured errors
// ---------------------------------------------------------------------------

/// Builds a structured JS error object: `{ kind, context, message }`.
///
/// `kind` is machine-readable (branch on it in UI code); `message` keeps
/// the Phase 0 convention `[kind] context` for console inspection
/// (SYSTEM_OVERVIEW §4: errors cross as structured objects).
fn error_js(kind: &str, context: &str) -> JsValue {
    let obj = serde_json::json!({
        "kind": kind,
        "context": context,
        "message": format!("[{kind}] {context}"),
    });
    // json_compatible(): maps serialize as plain JS objects, not ES Maps,
    // so the UI can branch on `err.kind` directly.
    let ser = serde_wasm_bindgen::Serializer::json_compatible();
    match obj.serialize(&ser) {
        Ok(v) => v,
        Err(_) => JsValue::from_str(&format!("[{kind}] {context}")),
    }
}

fn kernel_error_js(err: KernelError) -> JsValue {
    error_js(err.kind.as_str(), &err.context)
}

fn doc_error_js(err: forge_doc::DocError) -> JsValue {
    error_js(err.kind.as_str(), &err.context)
}

fn feature_error_js(err: FeatureError) -> JsValue {
    match err {
        FeatureError::Document { source } => doc_error_js(source),
        FeatureError::Evaluation {
            feature_id,
            name,
            source,
        } => error_js(
            "feature_failed",
            &format!("feature '{name}' ({feature_id}): {source}"),
        ),
    }
}

fn no_document_js() -> JsValue {
    error_js("invalid_input", "no document is open")
}

fn unknown_id_js(what: &str, id: &str) -> JsValue {
    error_js(
        "invalid_input",
        &format!("malformed {what} identifier '{id}'"),
    )
}

// ---------------------------------------------------------------------------
// Phase 0 demo surface (kept unchanged; web/phase0 demo depends on it)
// ---------------------------------------------------------------------------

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

/// The browser-facing kernel handle (Phase 0 demo surface).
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
        self.inner
            .make_box(forge_kernel::Vector3::new(sx, sy, sz))
            .map_err(kernel_error_js)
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
        use forge_kernel::{Point3, Vector3};
        let (groups, rest) = coords.as_chunks::<3>();
        if !rest.is_empty() {
            return Err(error_js(
                "invalid_input",
                &format!(
                    "extrude_polygon: coords length {} is not a multiple of 3",
                    coords.len()
                ),
            ));
        }
        let points: Vec<Point3> = groups
            .iter()
            .map(|c| Point3::new(c[0], c[1], c[2]))
            .collect();
        self.inner
            .extrude_polygon(&points, Vector3::new(dx, dy, dz))
            .map_err(kernel_error_js)
    }

    /// Union of two solids (mm³ semantics). Returns the result handle.
    pub fn union(&mut self, a: u32, b: u32) -> Result<u32, JsValue> {
        self.inner.union(a, b).map_err(kernel_error_js)
    }

    /// Set difference `a − b`. Returns the result handle.
    pub fn difference(&mut self, a: u32, b: u32) -> Result<u32, JsValue> {
        self.inner.difference(a, b).map_err(kernel_error_js)
    }

    /// Intersection of two solids. Returns the result handle.
    pub fn intersection(&mut self, a: u32, b: u32) -> Result<u32, JsValue> {
        self.inner.intersection(a, b).map_err(kernel_error_js)
    }

    /// Volume of a solid in mm³ (tessellation-based; exact for
    /// planar-faced solids, see ADR-0003).
    pub fn volume(&self, handle: u32) -> Result<f64, JsValue> {
        self.inner.volume(handle).map_err(kernel_error_js)
    }

    /// Surface area of a solid in mm² (tessellation-based).
    pub fn area(&self, handle: u32) -> Result<f64, JsValue> {
        self.inner.area(handle).map_err(kernel_error_js)
    }

    /// Face (B-rep surface) count of a solid.
    pub fn face_count(&self, handle: u32) -> Result<usize, JsValue> {
        self.inner.face_count(handle).map_err(kernel_error_js)
    }

    /// Edge count of a solid (sharing semantics are kernel-dependent;
    /// truck reports unshared per-face edges, see ADR-0003).
    pub fn edge_count(&self, handle: u32) -> Result<usize, JsValue> {
        self.inner.edge_count(handle).map_err(kernel_error_js)
    }

    /// Tessellates a solid at the given linear deflection (mm) and
    /// returns the render mesh.
    pub fn tessellate(&self, handle: u32, deflection: f64) -> Result<TriMesh, JsValue> {
        self.inner
            .tessellate(handle, deflection)
            .map_err(kernel_error_js)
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

// ---------------------------------------------------------------------------
// Phase 1 Engine: document command API
// ---------------------------------------------------------------------------

/// The application engine: owns the open document, the geometry kernel,
/// and the current body→handle evaluation.
///
/// Lifecycle: [`Engine::new_document`] or [`Engine::open_document`] opens
/// a document; every mutating command re-evaluates all feature histories
/// (Phase 1 has no dependency graph — full re-evaluation is cheap and
/// always correct) and returns the fresh document snapshot as JSON.
/// Geometry queries ([`Engine::body_mesh`], [`Engine::body_edges`],
/// [`Engine::body_volume`]) address bodies by their stable document IDs.
#[wasm_bindgen]
pub struct Engine {
    kernel: TruckKernel,
    document: Option<Document>,
    handles: HashMap<BodyId, SolidHandle>,
}

#[wasm_bindgen]
impl Engine {
    /// Creates an engine with no open document.
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self {
            kernel: TruckKernel::new(),
            document: None,
            handles: HashMap::new(),
        }
    }

    /// Name of the underlying geometry kernel (e.g. `truck`).
    pub fn kernel_name(&self) -> String {
        self.kernel.name().to_string()
    }

    /// The document format version this build writes and accepts.
    pub fn format_version(&self) -> u32 {
        SUPPORTED_FORMAT_VERSION
    }

    /// The application version recorded in saved documents.
    pub fn app_version(&self) -> String {
        APP_VERSION.to_string()
    }

    /// Creates a new document (with one default Part Studio), evaluates
    /// it, and returns the document snapshot JSON.
    pub fn new_document(&mut self, name: &str) -> Result<String, JsValue> {
        let mut doc = Document::new(name);
        doc.add_part_studio("Part Studio 1");
        self.document = Some(doc);
        self.reevaluate()?;
        self.snapshot()
    }

    /// Loads a `.fcad` document file (JSON envelope, ADR-0004), validates
    /// it, evaluates its histories, and returns the document snapshot
    /// JSON. Version mismatches and malformed files fail with structured
    /// errors; the previously open document is left untouched on failure.
    pub fn open_document(&mut self, json: &str) -> Result<String, JsValue> {
        let doc = load_document(json).map_err(doc_error_js)?;
        self.document = Some(doc);
        self.reevaluate()?;
        self.snapshot()
    }

    /// Serializes the open document to the `.fcad` JSON envelope
    /// (format_version + app_version + kernel metadata, ADR-0004). The
    /// in-memory document is validated first and never modified.
    pub fn save_json(&self) -> Result<String, JsValue> {
        let doc = self.document.as_ref().ok_or_else(no_document_js)?;
        save_document(doc, APP_VERSION, self.kernel.name()).map_err(doc_error_js)
    }

    /// The current document snapshot as JSON (the UI's rendering source).
    pub fn document_json(&self) -> Result<String, JsValue> {
        self.snapshot()
    }

    /// Appends a Part Studio and returns the updated snapshot JSON.
    pub fn add_part_studio(&mut self, name: &str) -> Result<String, JsValue> {
        let doc = self.document_mut()?;
        doc.add_part_studio(name);
        self.reevaluate()?;
        self.snapshot()
    }

    /// Removes a Part Studio (with its features and bodies) and returns
    /// the updated snapshot JSON. Other Part Studios are untouched.
    pub fn delete_part_studio(&mut self, studio_id: &str) -> Result<String, JsValue> {
        let id = PartStudioId::parse(studio_id)
            .ok_or_else(|| unknown_id_js("Part Studio", studio_id))?;
        {
            let doc = self.document_mut()?;
            doc.remove_part_studio(id).map_err(doc_error_js)?;
        }
        self.reevaluate()?;
        self.snapshot()
    }

    /// Adds a box seed feature to a Part Studio and returns the updated
    /// snapshot JSON. `size` and `position` are 3-element mm arrays.
    /// The feature auto-names itself (`Box n`) and creates one body.
    pub fn add_box_feature(
        &mut self,
        studio_id: &str,
        size: &[f64],
        position: &[f64],
    ) -> Result<String, JsValue> {
        let (size, position) = validate_triple("size", size, "position", position)?;
        let params = BoxParameters { size, position };
        self.mutate_studio(studio_id, |studio| {
            studio
                .add_box_feature(params)
                .map(|_| ())
                .map_err(doc_error_js)
        })?;
        self.reevaluate()?;
        self.snapshot()
    }

    /// Adds a cylinder seed feature to a Part Studio and returns the
    /// updated snapshot JSON. `position` is a 3-element mm array (base
    /// circle center). The feature auto-names itself (`Cylinder n`) and
    /// creates one body.
    pub fn add_cylinder_feature(
        &mut self,
        studio_id: &str,
        radius: f64,
        height: f64,
        position: &[f64],
    ) -> Result<String, JsValue> {
        let position = validate_position(position)?;
        let params = CylinderParameters {
            radius,
            height,
            position,
        };
        self.mutate_studio(studio_id, |studio| {
            studio
                .add_cylinder_feature(params)
                .map(|_| ())
                .map_err(doc_error_js)
        })?;
        self.reevaluate()?;
        self.snapshot()
    }

    /// Deletes a body and the feature that created it (the feature is the
    /// body's only source). Unrelated bodies are untouched (AC-1.8).
    /// Returns the updated snapshot JSON.
    pub fn delete_body(&mut self, body_id: &str) -> Result<String, JsValue> {
        let id = BodyId::parse(body_id).ok_or_else(|| unknown_id_js("body", body_id))?;
        let studio_id = {
            let doc = self.document.as_ref().ok_or_else(no_document_js)?;
            doc.find_body(id)
                .map(|(studio, _)| studio.id)
                .ok_or_else(|| error_js("invalid_input", &format!("unknown body '{body_id}'")))?
        };
        self.mutate_studio_id(studio_id, |studio| {
            studio.remove_body(id).map_err(doc_error_js)
        })?;
        self.reevaluate()?;
        self.snapshot()
    }

    /// Deletes a feature and every body it created. Returns the updated
    /// snapshot JSON.
    pub fn delete_feature(&mut self, feature_id: &str) -> Result<String, JsValue> {
        let id =
            FeatureId::parse(feature_id).ok_or_else(|| unknown_id_js("feature", feature_id))?;
        let studio_id = {
            let doc = self.document.as_ref().ok_or_else(no_document_js)?;
            doc.part_studios
                .iter()
                .find(|s| s.features.iter().any(|f| f.id == id))
                .map(|s| s.id)
                .ok_or_else(|| {
                    error_js("invalid_input", &format!("unknown feature '{feature_id}'"))
                })?
        };
        self.mutate_studio_id(studio_id, |studio| {
            studio.remove_feature(id).map_err(doc_error_js)
        })?;
        self.reevaluate()?;
        self.snapshot()
    }

    /// Tessellates a body's solid at the given linear deflection (mm)
    /// and returns the render mesh.
    pub fn body_mesh(&self, body_id: &str, deflection: f64) -> Result<TriMesh, JsValue> {
        let handle = self.lookup_handle(body_id)?;
        self.kernel
            .tessellate(handle, deflection)
            .map_err(kernel_error_js)
            .map(|m| TriMesh {
                positions: m.positions,
                normals: m.normals,
                indices: m.indices,
            })
    }

    /// Discretized CAD edge segments of a body: a flat array
    /// `[x1, y1, z1, x2, y2, z2, ...]` (mm), duplicates removed. Curved
    /// edges are sampled at [`EDGE_SAMPLES_PER_EDGE`] segments each.
    pub fn body_edges(&self, body_id: &str) -> Result<Vec<f64>, JsValue> {
        let handle = self.lookup_handle(body_id)?;
        self.kernel
            .edge_segments(handle, EDGE_SAMPLES_PER_EDGE)
            .map_err(kernel_error_js)
    }

    /// Volume of a body's solid in mm³ (tessellation-derived; exact for
    /// planar-faced solids, see ADR-0003).
    pub fn body_volume(&self, body_id: &str) -> Result<f64, JsValue> {
        let handle = self.lookup_handle(body_id)?;
        self.kernel.volume(handle).map_err(kernel_error_js)
    }

    // -- internals ---------------------------------------------------------

    fn document_mut(&mut self) -> Result<&mut Document, JsValue> {
        self.document.as_mut().ok_or_else(no_document_js)
    }

    fn mutate_studio(
        &mut self,
        studio_id: &str,
        f: impl FnOnce(&mut forge_doc::PartStudio) -> Result<(), JsValue>,
    ) -> Result<(), JsValue> {
        let id = PartStudioId::parse(studio_id)
            .ok_or_else(|| unknown_id_js("Part Studio", studio_id))?;
        self.mutate_studio_id(id, f)
    }

    fn mutate_studio_id(
        &mut self,
        studio_id: PartStudioId,
        f: impl FnOnce(&mut forge_doc::PartStudio) -> Result<(), JsValue>,
    ) -> Result<(), JsValue> {
        let doc = self.document_mut()?;
        let studio = doc.part_studio_mut(studio_id).ok_or_else(|| {
            error_js(
                "invalid_input",
                &format!("unknown Part Studio '{studio_id}'"),
            )
        })?;
        f(studio)
    }

    /// Re-evaluates every feature history with a fresh kernel (bounding
    /// registry growth: only current geometry is retained) and rebuilds
    /// the body→handle map.
    fn reevaluate(&mut self) -> Result<(), JsValue> {
        let doc = self.document.as_ref().ok_or_else(no_document_js)?;
        let mut kernel = TruckKernel::new();
        let eval = evaluate(&mut kernel, doc).map_err(feature_error_js)?;
        self.handles = eval
            .bodies
            .into_iter()
            .map(|b| (b.body_id, b.handle))
            .collect();
        self.kernel = kernel;
        Ok(())
    }

    fn lookup_handle(&self, body_id: &str) -> Result<u32, JsValue> {
        let id = BodyId::parse(body_id).ok_or_else(|| unknown_id_js("body", body_id))?;
        self.handles.get(&id).copied().ok_or_else(|| {
            error_js(
                "invalid_input",
                &format!("body '{body_id}' has no evaluated geometry"),
            )
        })
    }

    fn snapshot(&self) -> Result<String, JsValue> {
        let doc = self.document.as_ref().ok_or_else(no_document_js)?;
        serde_json::to_string(doc).map_err(|e| {
            error_js(
                "internal",
                &format!("failed to serialize document snapshot: {e}"),
            )
        })
    }
}

impl Default for Engine {
    fn default() -> Self {
        Self::new()
    }
}

/// Validates two 3-element f64 arrays, returning them as `[f64; 3]`s.
fn validate_triple(
    first_name: &str,
    first: &[f64],
    second_name: &str,
    second: &[f64],
) -> Result<([f64; 3], [f64; 3]), JsValue> {
    let a = validate_position_named(first_name, first)?;
    let b = validate_position_named(second_name, second)?;
    Ok((a, b))
}

/// Validates a single 3-element position array.
fn validate_position(position: &[f64]) -> Result<[f64; 3], JsValue> {
    validate_position_named("position", position)
}

fn validate_position_named(name: &str, v: &[f64]) -> Result<[f64; 3], JsValue> {
    if v.len() != 3 {
        return Err(error_js(
            "invalid_input",
            &format!("{name} must have exactly 3 components, got {}", v.len()),
        ));
    }
    if !v.iter().all(|x| x.is_finite()) {
        return Err(error_js(
            "invalid_input",
            &format!("{name} must contain finite numbers"),
        ));
    }
    Ok([v[0], v[1], v[2]])
}
