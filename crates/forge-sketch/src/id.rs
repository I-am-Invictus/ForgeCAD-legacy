//! Stable identifier newtypes for sketch objects.
//!
//! Sketches, entities, and constraints each carry a UUID v4 identifier
//! generated once and never reused (`DOCUMENT_MODEL.md` §1,
//! `ENGINEERING_STANDARDS.md` §5). Identifiers are the only way sketch
//! objects reference each other — never indices — so they survive
//! save/load, reordering, and deletion.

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
    /// Identifies a [`Sketch`](crate::sketch::Sketch).
    SketchId
);
define_id!(
    /// Identifies an [`Entity`](crate::geometry::Entity).
    EntityId
);
define_id!(
    /// Identifies a [`Constraint`](crate::constraints::Constraint).
    ConstraintId
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_unique_and_round_trip_through_string() {
        let a = EntityId::new();
        let b = EntityId::new();
        assert_ne!(a, b);
        let s = a.as_str();
        assert_eq!(EntityId::parse(&s), Some(a));
        assert_eq!(EntityId::parse("not-a-uuid"), None);
    }

    #[test]
    fn ids_serialize_as_plain_strings() {
        let id = ConstraintId::new();
        let json = serde_json::to_string(&id).unwrap();
        assert_eq!(json, format!("\"{}\"", id.as_str()));
        let back: ConstraintId = serde_json::from_str(&json).unwrap();
        assert_eq!(back, id);
    }
}
