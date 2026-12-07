//! Solid bodies within a Part Studio.
//!
//! A [`Body`] is an independent solid identified by a stable UUID. Bodies
//! are created by features and carry **no references to other bodies** —
//! independence is structural (invariant: no implicit cross-body
//! references, `PHASE_1.md` §3). Relationships between bodies can only be
//! introduced later by explicit features (Phase 3–4 booleans/targeting),
//! never by the body record itself.

use serde::{Deserialize, Serialize};

use crate::id::{BodyId, FeatureId};

/// An independent solid body inside a Part Studio.
///
/// Geometry is *not* stored here: the solid is derived by re-evaluating the
/// creating feature's parameters through the geometry kernel
/// (ADR-0004). The record holds identity and provenance only.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Body {
    /// Stable identifier; never reused or renumbered.
    pub id: BodyId,
    /// User-visible name (auto-generated at creation, e.g. `Box 1`).
    pub name: String,
    /// The feature that created this body. Deleting the body deletes the
    /// feature (the feature is the body's only source); deleting the
    /// feature deletes its bodies.
    pub created_by: FeatureId,
}

impl Body {
    /// Creates a body record with a fresh identifier.
    pub fn new(name: impl Into<String>, created_by: FeatureId) -> Self {
        Self {
            id: BodyId::new(),
            name: name.into(),
            created_by,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn body_carries_no_cross_references() {
        // Structural guarantee: the Body type has exactly three fields
        // (id, name, created_by). This test documents and pins that
        // invariant — if a reference field is ever added, serde will
        // expose it and this test's field-count assertion fails.
        let feature = FeatureId::new();
        let body = Body::new("Box 1", feature);
        let json = serde_json::to_value(&body).unwrap();
        let obj = json.as_object().unwrap();
        assert_eq!(obj.len(), 3, "Body must not carry extra reference fields");
        assert!(obj.contains_key("id"));
        assert!(obj.contains_key("name"));
        assert_eq!(obj["created_by"].as_str(), Some(feature.as_str().as_str()));
    }
}
