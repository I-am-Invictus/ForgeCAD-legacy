//! Kernel-independent mesh output type for rendering.

/// A triangle mesh produced by kernel tessellation, ready for transfer over
/// the WASM boundary and rendering (e.g. Three.js `BufferGeometry`).
///
/// Units: positions and normals are in millimeters (directionless) per
/// `ENGINEERING_STANDARDS.md` §6.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Mesh {
    /// Vertex positions, flat `[x, y, z]` triples.
    pub positions: Vec<[f32; 3]>,
    /// Per-vertex normals, parallel to `positions`. May be empty if the
    /// kernel did not provide normals; renderers may recompute them.
    pub normals: Vec<[f32; 3]>,
    /// Triangle indices into `positions`; length is always a multiple of 3.
    pub indices: Vec<u32>,
}

impl Mesh {
    /// Number of triangles (`indices.len() / 3`).
    pub fn triangle_count(&self) -> usize {
        self.indices.len() / 3
    }

    /// True when the mesh is internally consistent: indices reference
    /// existing positions, index count is a multiple of 3, and normals (if
    /// present) match the position count.
    pub fn is_valid(&self) -> bool {
        if !self.indices.len().is_multiple_of(3) {
            return false;
        }
        if !self.normals.is_empty() && self.normals.len() != self.positions.len() {
            return false;
        }
        self.indices
            .iter()
            .all(|&i| (i as usize) < self.positions.len())
    }
}
