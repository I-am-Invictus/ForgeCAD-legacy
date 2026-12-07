//! ForgeCAD geometry-kernel facade.
//!
//! This crate defines the kernel-independent interface the rest of the
//! engine builds on (see `docs/architecture/GEOMETRY_KERNEL.md` §3).
//! Kernel-specific types must never leak past this boundary; adapters map
//! to and from these types.
//!
//! # Units
//!
//! All lengths are in **millimeters** at this API boundary, per
//! `ENGINEERING_STANDARDS.md` §6. Angles are in degrees where applicable.

pub mod error;
pub mod kernel;
pub mod mesh;

pub use error::{KernelError, KernelErrorKind};
pub use kernel::{GeometryKernel, Point3, SolidHandle, Vector3};
pub use mesh::Mesh;
