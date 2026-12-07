//! Stable identifier newtypes.
//!
//! Every persisted object (document, Part Studio, body, feature) carries a
//! UUID v4 identifier generated once and never reused
//! (`ENGINEERING_STANDARDS.md` §5, `DOCUMENT_MODEL.md` §1). Identifiers are
//! the only way objects reference each other — never indices or pointers —
//! so they survive save/load, reordering, and deletion.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

macro_rules! define_id {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(Uuid);

        impl $name {
            /// Generates a fresh random identifier (UUID v4).
            pub fn new() -> Self {
                Self(Uuid::new_v4())
            }

            /// The canonical hyphenated string form.
            pub fn as_str(&self) -> String {
                self.0.to_string()
            }

            /// Parses from the canonical string form; `None` if malformed
            /// or not a UUID.
            pub fn parse(s: &str) -> Option<Self> {
                Uuid::parse_str(s).ok().map(Self)
            }
        }

        impl Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "{}", self.0)
            }
        }

        impl FromStr for $name {
            type Err = uuid::Error;
            fn from_str(s: &str) -> Result<Self, Self::Err> {
                Uuid::parse_str(s).map(Self)
            }
        }
    };
}

define_id!(
    /// Identifies a [`Document`](crate::document::Document).
    DocumentId
);
define_id!(
    /// Identifies a [`PartStudio`](crate::document::PartStudio).
    PartStudioId
);
define_id!(
    /// Identifies a [`Body`](crate::body::Body).
    BodyId
);
define_id!(
    /// Identifies a [`Feature`](crate::feature::Feature).
    FeatureId
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_unique_and_round_trip_through_string() {
        let a = BodyId::new();
        let b = BodyId::new();
        assert_ne!(a, b);
        let s = a.as_str();
        assert_eq!(BodyId::parse(&s), Some(a));
        assert_eq!(BodyId::parse("not-a-uuid"), None);
        assert_eq!(s.len(), 36);
    }

    #[test]
    fn ids_serialize_as_plain_strings() {
        let id = FeatureId::new();
        let json = serde_json::to_string(&id).unwrap();
        assert_eq!(json, format!("\"{}\"", id.as_str()));
        let back: FeatureId = serde_json::from_str(&json).unwrap();
        assert_eq!(back, id);
    }
}
