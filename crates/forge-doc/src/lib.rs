//! ForgeCAD document model: the persistence root and its invariants.
//!
//! Hierarchy (`DOCUMENT_MODEL.md` §1, AGENTS.md §3.5–3.7):
//!
//! ```text
//! Document (persistence root, versioned)
//!  └── PartStudio[]            (independent modeling environments)
//!       ├── Body[]             (independent solids; no implicit cross-refs)
//!       ├── Feature[]          (ONE shared ordered history per Part Studio)
//!       └── ReferenceGeometry  (origin + reference planes; data only)
//! ```
//!
//! This crate is **pure data**: no geometry-kernel dependency, no DOM, no
//! browser assumptions. Geometry is derived from feature parameters by the
//! feature engine (`forge-features`) at evaluation time and is never
//! persisted (ADR-0004).
//!
//! # Invariants (enforced by `validate`, exercised by tests)
//!
//! 1. A document contains multiple independent Part Studios.
//! 2. Each Part Studio has its own feature history.
//! 3. Each Part Studio contains multiple independent bodies.
//! 4. Body and feature identifiers are stable UUIDs across save/load.
//! 5. History ordering is deterministic (Vec order = user-visible truth).
//! 6. Bodies carry no implicit cross-references (structural).
//! 7. Deleting a body removes only its own feature/body (AC-1.8).
//! 8. Invalid references and malformed documents produce structured
//!    [`DocError`]s — never panics, never silent acceptance.

pub mod body;
pub mod document;
pub mod error;
pub mod feature;
pub mod id;
pub mod persistence;

pub use body::Body;
pub use document::{Document, PartStudio, ReferenceGeometry, ReferencePlane};
pub use error::{DocError, DocErrorKind};
pub use feature::{BoxParameters, CylinderParameters, Feature, FeatureKind, FeatureStatus};
pub use id::{BodyId, DocumentId, FeatureId, PartStudioId};
pub use persistence::{
    load, migrate_value, save, DocumentFile, KernelMeta, Migration, SUPPORTED_FORMAT_VERSION,
};
