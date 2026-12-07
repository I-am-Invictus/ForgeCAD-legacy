//! Structured kernel errors.
//!
//! Kernel failures must always propagate as [`KernelError`] with a machine-
//! readable [`KernelErrorKind`] and human-readable context (AGENTS.md §4:
//! never silently ignore geometry errors).

use std::fmt;

/// Machine-readable classification of a kernel failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KernelErrorKind {
    /// The caller supplied invalid input (bad dimensions, degenerate
    /// polygon, unknown handle, ...).
    InvalidInput,
    /// A geometric operation failed on valid input (boolean did not
    /// converge, planar face could not be attached, ...).
    OperationFailed,
    /// The requested operation is not supported by the active kernel.
    Unsupported,
    /// Tessellation/meshing failed or produced an invalid mesh.
    Meshing,
    /// An internal inconsistency that should not happen; always a bug.
    Internal,
}

impl KernelErrorKind {
    /// Stable string form used in logs, JSON, and UI surfacing.
    pub fn as_str(&self) -> &'static str {
        match self {
            KernelErrorKind::InvalidInput => "invalid_input",
            KernelErrorKind::OperationFailed => "operation_failed",
            KernelErrorKind::Unsupported => "unsupported",
            KernelErrorKind::Meshing => "meshing",
            KernelErrorKind::Internal => "internal",
        }
    }
}

/// A structured kernel error: kind + context.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KernelError {
    /// Machine-readable classification.
    pub kind: KernelErrorKind,
    /// Human-readable context describing what was attempted and why it
    /// failed. Must never be empty.
    pub context: String,
}

impl KernelError {
    /// Creates a new error of the given kind. Panics if `context` is empty.
    pub fn new(kind: KernelErrorKind, context: impl Into<String>) -> Self {
        let context = context.into();
        assert!(!context.is_empty(), "KernelError context must not be empty");
        Self { kind, context }
    }

    /// Convenience constructor for [`KernelErrorKind::InvalidInput`].
    pub fn invalid_input(context: impl Into<String>) -> Self {
        Self::new(KernelErrorKind::InvalidInput, context)
    }

    /// Convenience constructor for [`KernelErrorKind::OperationFailed`].
    pub fn operation_failed(context: impl Into<String>) -> Self {
        Self::new(KernelErrorKind::OperationFailed, context)
    }

    /// Convenience constructor for [`KernelErrorKind::Unsupported`].
    pub fn unsupported(context: impl Into<String>) -> Self {
        Self::new(KernelErrorKind::Unsupported, context)
    }

    /// Convenience constructor for [`KernelErrorKind::Meshing`].
    pub fn meshing(context: impl Into<String>) -> Self {
        Self::new(KernelErrorKind::Meshing, context)
    }
}

impl fmt::Display for KernelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}] {}", self.kind.as_str(), self.context)
    }
}

impl std::error::Error for KernelError {}
