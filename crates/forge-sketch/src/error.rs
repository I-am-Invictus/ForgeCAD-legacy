//! Structured sketch errors.
//!
//! Every failure mode of the sketch model is expressed as a
//! [`SketchError`] with a machine-readable [`SketchErrorKind`] and
//! human-readable context (AGENTS.md §4: failures propagate and are
//! surfaced, never swallowed). Numerical solver outcomes are **not**
//! errors — they are reported through [`SolveReport`](crate::solver::SolveReport)
//! states; this type covers structural/invalid-input problems.

use std::fmt;

/// Machine-readable classification of a sketch failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SketchErrorKind {
    /// The input is not structurally valid (non-finite parameters,
    /// non-positive radii, degenerate geometry, bad constraint values).
    InvalidInput,
    /// A constraint references an entity or point that does not exist.
    InvalidReference,
    /// A constraint is structurally valid but semantically wrong for the
    /// referenced entities (e.g. `Horizontal` on a circle, mismatched
    /// `Equal` operands, duplicated `Fixed`).
    InvalidConstraint,
    /// An internal inconsistency that should not happen; always a bug.
    Internal,
}

impl SketchErrorKind {
    /// Stable string form used in logs, JSON, and UI surfacing.
    pub fn as_str(&self) -> &'static str {
        match self {
            SketchErrorKind::InvalidInput => "invalid_input",
            SketchErrorKind::InvalidReference => "invalid_reference",
            SketchErrorKind::InvalidConstraint => "invalid_constraint",
            SketchErrorKind::Internal => "internal",
        }
    }
}

impl fmt::Display for SketchErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A structured sketch error: kind + context.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("[{kind}] {context}")]
pub struct SketchError {
    /// Machine-readable classification.
    pub kind: SketchErrorKind,
    /// Human-readable context describing what was attempted and why it
    /// failed. Must never be empty.
    pub context: String,
}

impl SketchError {
    /// Creates a new error of the given kind. Panics if `context` is empty
    /// (programming error: every construction site must explain itself).
    pub fn new(kind: SketchErrorKind, context: impl Into<String>) -> Self {
        let context = context.into();
        assert!(!context.is_empty(), "SketchError context must not be empty");
        Self { kind, context }
    }

    /// Convenience constructor for [`SketchErrorKind::InvalidInput`].
    pub fn invalid_input(context: impl Into<String>) -> Self {
        Self::new(SketchErrorKind::InvalidInput, context)
    }

    /// Convenience constructor for [`SketchErrorKind::InvalidReference`].
    pub fn invalid_reference(context: impl Into<String>) -> Self {
        Self::new(SketchErrorKind::InvalidReference, context)
    }

    /// Convenience constructor for [`SketchErrorKind::InvalidConstraint`].
    pub fn invalid_constraint(context: impl Into<String>) -> Self {
        Self::new(SketchErrorKind::InvalidConstraint, context)
    }

    /// Convenience constructor for [`SketchErrorKind::Internal`].
    pub fn internal(context: impl Into<String>) -> Self {
        Self::new(SketchErrorKind::Internal, context)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_includes_kind_and_context() {
        let err = SketchError::invalid_input("radius must be positive");
        assert_eq!(err.to_string(), "[invalid_input] radius must be positive");
        assert_eq!(err.kind.as_str(), "invalid_input");
    }

    #[test]
    #[should_panic]
    fn empty_context_is_a_programming_error() {
        let _ = SketchError::invalid_input("");
    }
}
