//! Sketch coordinate planes.
//!
//! A sketch lives in 2D `(u, v)` coordinates on one of the Part Studio's
//! three default reference planes (`forge-doc` `ReferenceGeometry`). The
//! `(u, v)` axes are chosen so that `u × v = plane normal` (right-handed),
//! matching the plane conventions documented in `forge-doc`:
//!
//! | Plane | Normal | u axis | v axis | `(u,v) → 3D` |
//! |---|---|---|---|---|
//! | Top   | `+Z` | `+X` | `+Y` | `(u, v, 0)` |
//! | Front | `-Y` | `+X` | `+Z` | `(u, 0, v)` |
//! | Right | `+X` | `+Y` | `+Z` | `(0, u, v)` |
//!
//! Phase 2 supports only the three default planes; sketches on arbitrary
//! planar faces arrive with Phase 5 (see `KNOWN_LIMITATIONS.md`).

use serde::{Deserialize, Serialize};

/// The reference plane a sketch is drawn on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SketchPlane {
    /// XY plane, normal `+Z` (the document "Top" plane).
    Top,
    /// XZ plane, normal `-Y` (the document "Front" plane).
    Front,
    /// YZ plane, normal `+X` (the document "Right" plane).
    Right,
}

impl SketchPlane {
    /// Maps sketch coordinates `(u, v)` (mm) to 3D document coordinates
    /// (mm), right-handed with the plane normal.
    pub fn to_3d(self, u: f64, v: f64) -> [f64; 3] {
        match self {
            SketchPlane::Top => [u, v, 0.0],
            SketchPlane::Front => [u, 0.0, v],
            SketchPlane::Right => [0.0, u, v],
        }
    }

    /// Projects a 3D document point onto the plane, returning `(u, v)`.
    /// The normal component of `p` is ignored (the point is assumed to lie
    /// on the plane, or its projection is taken).
    pub fn from_3d(self, p: [f64; 3]) -> (f64, f64) {
        match self {
            SketchPlane::Top => (p[0], p[1]),
            SketchPlane::Front => (p[0], p[2]),
            SketchPlane::Right => (p[1], p[2]),
        }
    }

    /// The reference-plane name this sketch plane corresponds to in
    /// `forge-doc`'s default `ReferenceGeometry` (fixed order Top, Front,
    /// Right).
    pub fn reference_name(self) -> &'static str {
        match self {
            SketchPlane::Top => "Top",
            SketchPlane::Front => "Front",
            SketchPlane::Right => "Right",
        }
    }

    /// Parses a plane from its reference name (case-insensitive).
    pub fn from_reference_name(name: &str) -> Option<Self> {
        match name.to_ascii_lowercase().as_str() {
            "top" => Some(SketchPlane::Top),
            "front" => Some(SketchPlane::Front),
            "right" => Some(SketchPlane::Right),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plane_axes_are_right_handed_with_the_reference_normal() {
        // u × v must equal the plane normal for each plane.
        let cross = |a: [f64; 3], b: [f64; 3]| {
            [
                a[1] * b[2] - a[2] * b[1],
                a[2] * b[0] - a[0] * b[2],
                a[0] * b[1] - a[1] * b[0],
            ]
        };
        let normals = [
            (SketchPlane::Top, [0.0, 0.0, 1.0]),
            (SketchPlane::Front, [0.0, -1.0, 0.0]),
            (SketchPlane::Right, [1.0, 0.0, 0.0]),
        ];
        for (plane, normal) in normals {
            let u = cross([1.0, 0.0, 0.0], [0.0, 0.0, 0.0]); // dummy
            let _ = u;
            let eu = plane.to_3d(1.0, 0.0);
            let ev = plane.to_3d(0.0, 1.0);
            let n = cross(eu, ev);
            for i in 0..3 {
                assert!(
                    (n[i] - normal[i]).abs() < 1e-12,
                    "{plane:?}: u×v = {n:?}, expected normal {normal:?}"
                );
            }
        }
    }

    #[test]
    fn round_trip_3d_projection() {
        for plane in [SketchPlane::Top, SketchPlane::Front, SketchPlane::Right] {
            let (u, v) = plane.from_3d(plane.to_3d(3.5, -2.25));
            assert!((u - 3.5).abs() < 1e-12);
            assert!((v - (-2.25)).abs() < 1e-12);
        }
    }

    #[test]
    fn reference_names_match_forge_doc_conventions() {
        assert_eq!(SketchPlane::Top.reference_name(), "Top");
        assert_eq!(SketchPlane::Front.reference_name(), "Front");
        assert_eq!(SketchPlane::Right.reference_name(), "Right");
        assert_eq!(
            SketchPlane::from_reference_name("front"),
            Some(SketchPlane::Front)
        );
        assert_eq!(SketchPlane::from_reference_name("nope"), None);
    }
}
