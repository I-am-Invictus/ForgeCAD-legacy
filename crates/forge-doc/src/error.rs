//! Structured document errors.
//!
//! Every failure mode of the document model and its persistence layer is
//! expressed as a [`DocError`] with a machine-readable [`DocErrorKind`] and
//! human-readable context (AGENTS.md §4: failures propagate and are
//! surfaced, never swallowed; ENGINEERING_STANDARDS.md §8: malformed input
//! produces errors, never panics).

use std::fmt;

/// Machine-readable classification of a document failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocErrorKind {
    /// The input is not structurally valid (bad JSON, missing or wrongly
    /// typed fields, unknown enum variants).
    Malformed,
    /// The structure is valid but violates a document invariant (duplicate
    /// or dangling IDs, invalid feature parameters, ...).
    InvalidDocument,
    /// `format_version` is newer than the loader supports; the loader
    /// refuses to guess forward.
    VersionTooNew,
    /// `format_version` is older than supported and no migration is
    /// registered for it; the loader refuses to guess.
    VersionUnsupported,
    /// An internal inconsistency that should not happen; always a bug.
    Internal,
}

impl DocErrorKind {
    /// Stable string form used in logs, JSON, and UI surfacing.
    pub fn as_str(&self) -> &'static str {
        match self {
            DocErrorKind::Malformed => "malformed",
            DocErrorKind::InvalidDocument => "invalid_document",
            DocErrorKind::VersionTooNew => "version_too_new",
            DocErrorKind::VersionUnsupported => "version_unsupported",
            DocErrorKind::Internal => "internal",
        }
    }
}

impl fmt::Display for DocErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A structured document error: kind + context.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("[{kind}] {context}")]
pub struct DocError {
    /// Machine-readable classification.
    pub kind: DocErrorKind,
    /// Human-readable context describing what was attempted and why it
    /// failed. Must never be empty.
    pub context: String,
}

impl DocError {
    /// Creates a new error of the given kind. Panics if `context` is empty
    /// (programming error: every construction site must explain itself).
    pub fn new(kind: DocErrorKind, context: impl Into<String>) -> Self {
        let context = context.into();
        assert!(!context.is_empty(), "DocError context must not be empty");
        Self { kind, context }
    }

    /// Convenience constructor for [`DocErrorKind::Malformed`].
    pub fn malformed(context: impl Into<String>) -> Self {
        Self::new(DocErrorKind::Malformed, context)
    }

    /// Convenience constructor for [`DocErrorKind::InvalidDocument`].
    pub fn invalid_document(context: impl Into<String>) -> Self {
        Self::new(DocErrorKind::InvalidDocument, context)
    }

    /// Convenience constructor for [`DocErrorKind::VersionTooNew`].
    pub fn version_too_new(context: impl Into<String>) -> Self {
        Self::new(DocErrorKind::VersionTooNew, context)
    }

    /// Convenience constructor for [`DocErrorKind::VersionUnsupported`].
    pub fn version_unsupported(context: impl Into<String>) -> Self {
        Self::new(DocErrorKind::VersionUnsupported, context)
    }

    /// Convenience constructor for [`DocErrorKind::Internal`].
    pub fn internal(context: impl Into<String>) -> Self {
        Self::new(DocErrorKind::Internal, context)
    }

    /// Wraps a [`serde_json::Error`] as a [`DocErrorKind::Malformed`] error
    /// with the given operation context.
    pub fn json(err: serde_json::Error, context: impl Into<String>) -> Self {
        Self::malformed(format!("{}: {err}", context.into()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_includes_kind_and_context() {
        let err = DocError::version_too_new("format_version 99 > 1");
        assert_eq!(err.to_string(), "[version_too_new] format_version 99 > 1");
        assert_eq!(err.kind.as_str(), "version_too_new");
    }
}
