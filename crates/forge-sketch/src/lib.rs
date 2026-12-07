//! ForgeCAD parametric sketch engine.
//!
//! A genuine constraint-solving 2D sketch system (`PHASE_2.md`,
//! `SKETCH_SOLVER.md`): geometry entities with stable IDs, geometric +
//! dimensional constraints with stable IDs, and a numerical solver with
//! honest degrees-of-freedom (DOF) reporting.
//!
//! # Design
//!
//! - **Entities** ([`geometry`]): points, line segments, circles, arcs.
//!   Each has a stable [`EntityId`](id::EntityId), a fixed parameter
//!   vector (the solver's variables), and a construction flag.
//! - **Constraints** ([`constraints`]): the geometric set (coincident,
//!   horizontal, vertical, parallel, perpendicular, tangent, equal,
//!   concentric, symmetric, midpoint-on, point-on-curve, fixed/grounded)
//!   and the dimensional set (distance, point–line distance, distance
//!   X/Y, radius, diameter, angle). Each has a stable
//!   [`ConstraintId`](id::ConstraintId).
//! - **Solver** ([`solver`]): Levenberg–Marquardt over the entity
//!   parameter vector with a finite-difference Jacobian, rank-based DOF
//!   analysis, explicit solver states
//!   (`Solved | UnderConstrained(n) | OverConstrained | FailedToConverge`),
//!   an iteration budget, and structured diagnostics. No NaN/Inf escapes:
//!   non-finite steps are rejected and the final geometry is verified.
//! - **Sketch** ([`sketch`]): the aggregate — entities + constraints on a
//!   [`SketchPlane`](plane::SketchPlane) — with validation, cascade
//!   deletion, and `solve`.
//!
//! The crate is **pure computation**: no DOM, no WebGL, no browser
//! assumptions (AGENTS.md §3.9). It is consumed headlessly by
//! `forge-doc`/`forge-features` and through `forge-wasm` by the browser.
//!
//! # Units
//!
//! Millimeters and radians throughout, per `ENGINEERING_STANDARDS.md` §6.

pub mod constraints;
pub mod error;
pub mod geometry;
pub mod id;
pub mod math;
pub mod plane;
pub mod sketch;
pub mod solver;

pub use constraints::{Constraint, ConstraintKind};
pub use error::{SketchError, SketchErrorKind};
pub use geometry::{CurvePoint, Entity, EntityKind, PointRef};
pub use id::{ConstraintId, EntityId, SketchId};
pub use plane::SketchPlane;
pub use sketch::Sketch;
pub use solver::{SolveReport, SolverOptions, SolverState};
