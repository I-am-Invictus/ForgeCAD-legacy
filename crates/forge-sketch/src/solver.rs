//! The constraint solver: Levenberg–Marquardt over the entity parameter
//! vector with rank-based degrees-of-freedom analysis.
//!
//! # Algorithm (recorded per `SKETCH_SOLVER.md` §4 / §7, ADR-0006)
//!
//! The sketch's free (non-grounded) entities contribute a parameter vector
//! `x ∈ ℝⁿ` (see [`geometry`](crate::geometry) for the per-entity layout).
//! Every constraint contributes one or more scalar **residual** rows
//! `rᵢ(x)` that vanish when the constraint is satisfied. Solving the
//! sketch means finding `x` with `‖r(x)‖ ≈ 0`.
//!
//! We use **Levenberg–Marquardt** (LM), a damped Gauss–Newton method for
//! nonlinear least squares:
//!
//! 1. Evaluate residuals `r(x)` and the Jacobian `J = ∂r/∂x` by central
//!    finite differences.
//! 2. Solve the damped normal equations `(JᵀJ + λ·diag(JᵀJ) + εI) δ = −Jᵀr`.
//! 3. Accept the step if it reduces `½‖r‖²` (shrinking λ), otherwise reject
//!    it and grow λ. Repeat within an iteration budget.
//!
//! LM is chosen over a pure Newton method because sketch systems are
//! frequently rank-deficient (under-constrained) or nearly so; the `λ`
//! damping keeps the normal equations positive definite and the steps
//! bounded, which makes the iteration robust and deterministic.
//!
//! # Degrees of freedom (rank-based, never count-based)
//!
//! `DOF = n − rank(J)`, computed at the solution by Gaussian elimination
//! with partial pivoting. This is **not** `n − (number of constraints)`:
//! redundant constraints (rows that are linear combinations of others) and
//! coupled constraints are handled by the rank, so a sketch is reported
//! `Solved` only when it genuinely has no free parameters left.
//!
//! # Solver states
//!
//! | State | Meaning |
//! |---|---|
//! | `Solved` | converged (`max|rᵢ| ≤ tol`) and `DOF == 0`, no redundancy |
//! | `UnderConstrained(n)` | converged and `DOF == n > 0` |
//! | `OverConstrained` | `redundant == m − rank(J) > 0` (over-determined), **or** the system is contradictory (converged to a non-zero residual floor) |
//! | `FailedToConverge` | iteration budget exhausted / numerical failure without a detectable contradiction |
//!
//! `redundant > 0` with zero residuals means the system is over-determined
//! but *consistent* (the geometry is correct; the user has redundant
//! constraints). A non-zero residual floor means the constraints
//! *contradict* each other; the conflicting constraints are reported and
//! the geometry is **not** presented as solved (AGENTS.md §4: never fake
//! geometry).
//!
//! # Numerical stability
//!
//! - **Tolerances** ([`SolverOptions`]): residual convergence `1e-9`,
//!   relative rank pivot `1e-7`, finite-difference step `1e-6` (scaled by
//!   `max(1, |x|)`).
//! - **Iteration budget**: 200 LM iterations by default; live drag re-solve
//!   warm-starts from the current geometry, so it typically converges in a
//!   handful of iterations (measured in `PHASE_2.md`).
//! - **No NaN/Inf escapes**: every candidate step is checked for finiteness
//!   before acceptance; a non-finite residual or step is rejected (λ grows).
//!   The final geometry is verified finite before being written back; if it
//!   is not, the solve reports `FailedToConverge` instead of corrupting the
//!   sketch.
//! - **Determinism**: LM has no random component; given identical input
//!   geometry and constraints the iteration sequence — and therefore the
//!   result — is identical.
//!
//! # Units
//!
//! Millimeters and radians throughout.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::constraints::{Constraint, ConstraintKind};
use crate::error::SketchError;
use crate::geometry::{resolve_point_ref, EntityKind, PointRef, MAX_PARAMS};
use crate::id::{ConstraintId, EntityId};
use crate::math;
use crate::sketch::Sketch;

/// Tunable solver parameters. The defaults are the Phase 2 production
/// values; tests may tighten/loosen them to probe numerical behaviour.
#[derive(Debug, Clone, PartialEq)]
pub struct SolverOptions {
    /// Maximum Levenberg–Marquardt iterations per solve.
    pub max_iterations: u32,
    /// A solve is converged when every residual row satisfies
    /// `|rᵢ| ≤ tol_residual`.
    pub tol_residual: f64,
    /// Relative pivot tolerance for numerical rank: a pivot is counted as
    /// independent only when `|pivot| > tol_rank · max|J|`.
    pub tol_rank: f64,
    /// Central finite-difference step, scaled by `max(1, |xⱼ|)`.
    pub fd_step: f64,
    /// Consecutive non-improving iterations after which the solve is
    /// declared stalled (used to detect contradictory systems).
    pub stall_iterations: u32,
    /// Initial LM damping parameter λ.
    pub lambda0: f64,
}

impl Default for SolverOptions {
    fn default() -> Self {
        Self {
            max_iterations: 200,
            tol_residual: 1e-9,
            tol_rank: 1e-7,
            fd_step: 1e-6,
            stall_iterations: 8,
            lambda0: 1e-3,
        }
    }
}

/// The outcome state of a solve (`SKETCH_SOLVER.md` §4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SolverState {
    /// Converged and fully constrained (`DOF == 0`). May still contain
    /// redundant (consistent) equations, reported via
    /// [`SolveReport::redundant`] and a diagnostic.
    Solved,
    /// Converged with `n > 0` free degrees of freedom remaining.
    UnderConstrained(usize),
    /// Contradictory: the constraints cannot all be satisfied at once (the
    /// solve did not converge and [`SolveReport::conflicting`] identifies
    /// the offending constraints). A *consistent* over-determined system
    /// (redundant but solvable — e.g. a 3-point arc) is [`SolverState::Solved`]
    /// with [`SolveReport::redundant`] `> 0`, not this state. See ADR-0006.
    OverConstrained,
    /// The iteration budget was exhausted or a numerical failure occurred
    /// without a detectable contradiction.
    FailedToConverge,
}

impl SolverState {
    /// A short human-readable label for UI display.
    pub fn label(&self) -> String {
        match self {
            SolverState::Solved => "Solved".to_string(),
            SolverState::UnderConstrained(n) => format!("Under-constrained ({n} DOF)"),
            SolverState::OverConstrained => "Over-constrained".to_string(),
            SolverState::FailedToConverge => "Failed to converge".to_string(),
        }
    }

    /// Whether the geometry produced by this solve may be treated as valid
    /// (i.e. all constraints are satisfied). Only [`SolverState::Solved`]
    /// and [`SolverState::UnderConstrained`] qualify; an
    /// [`SolverState::OverConstrained`] contradiction or
    /// [`SolverState::FailedToConverge`] must never be presented as solved
    /// geometry.
    pub fn is_geometry_valid(&self) -> bool {
        matches!(self, SolverState::Solved | SolverState::UnderConstrained(_))
    }
}

/// The structured result of solving a sketch.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SolveReport {
    /// The outcome state.
    pub state: SolverState,
    /// Free degrees of freedom at the solution (`n_vars − rank(J)`).
    pub dof: usize,
    /// Number of solver variables (free entity parameters).
    pub variables: usize,
    /// Number of residual rows (constraint equations).
    pub equations: usize,
    /// LM iterations performed.
    pub iterations: u32,
    /// Largest absolute residual row at the final point.
    pub max_residual: f64,
    /// Redundant equation count (`equations − rank(J)`); `> 0` means the
    /// system is over-determined. When over-determined *and* consistent
    /// (converged, `dof == 0`) the state is [`SolverState::Solved`] and this
    /// is surfaced as a diagnostic rather than a failure (ADR-0006).
    pub redundant: usize,
    /// Constraints whose residuals remain significant at the final point
    /// (populated when the system is contradictory).
    pub conflicting: Vec<ConstraintId>,
    /// Human-readable diagnostics (empty-sketch note, redundancy vs.
    /// contradiction explanation, numerical warnings).
    pub diagnostics: Vec<String>,
}

// ---------------------------------------------------------------------------
// Variable layout
// ---------------------------------------------------------------------------

/// Maps free (non-grounded) entities onto a contiguous parameter vector.
/// Grounded entities are excluded entirely — their parameters are constant
/// and the solver can never move them.
#[derive(Debug, Clone, Default)]
pub struct VariableLayout {
    /// `(entity, offset, count)` for each free entity, in sketch order.
    slots: Vec<(EntityId, usize, usize)>,
    total: usize,
}

impl VariableLayout {
    /// Builds the layout for `sketch`, excluding grounded entities.
    pub fn build(sketch: &Sketch, grounded: &HashSet<EntityId>) -> Self {
        let mut slots = Vec::new();
        let mut offset = 0;
        for entity in &sketch.entities {
            if grounded.contains(&entity.id) {
                continue;
            }
            let count = entity.param_count();
            slots.push((entity.id, offset, count));
            offset += count;
        }
        Self {
            slots,
            total: offset,
        }
    }

    /// Total number of solver variables.
    pub fn total(&self) -> usize {
        self.total
    }

    /// The `(offset, count)` slot for a free entity, if any.
    pub fn slot(&self, id: EntityId) -> Option<(usize, usize)> {
        self.slots
            .iter()
            .find(|(eid, _, _)| *eid == id)
            .map(|(_, off, count)| (*off, *count))
    }

    /// Packs the free entities' current parameters into a variable vector.
    pub fn pack(&self, sketch: &Sketch) -> Vec<f64> {
        let mut x = vec![0.0; self.total];
        for (id, off, count) in &self.slots {
            if let Some(entity) = sketch.entity(*id) {
                let mut buf = [0.0; MAX_PARAMS];
                entity.kind.write_params(&mut buf[..*count]);
                x[*off..*off + *count].copy_from_slice(&buf[..*count]);
            }
        }
        x
    }

    /// Unpacks a solved variable vector back into the sketch's entities.
    /// Grounded entities are left untouched.
    pub fn unpack(&self, x: &[f64], sketch: &mut Sketch) {
        for (id, off, count) in &self.slots {
            if let Some(entity) = sketch.entity_mut(*id) {
                entity.kind = entity.kind.read_params(&x[*off..*off + *count]);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Solver
// ---------------------------------------------------------------------------

/// What a single LM run produced (before state classification).
struct RunInfo {
    x: Vec<f64>,
    iterations: u32,
    converged: bool,
    max_residual: f64,
    stalled: bool,
    diagnostics: Vec<String>,
}

/// The LM solver bound to one sketch + layout.
struct Solver<'a> {
    sketch: &'a Sketch,
    layout: &'a VariableLayout,
    options: SolverOptions,
}

impl<'a> Solver<'a> {
    fn new(sketch: &'a Sketch, layout: &'a VariableLayout, options: SolverOptions) -> Self {
        Self {
            sketch,
            layout,
            options,
        }
    }

    /// Reads an entity's parameters into `out` (free → from `x`, grounded
    /// → stored constants). Returns the parameter count.
    fn params(&self, id: EntityId, x: &[f64], out: &mut [f64; MAX_PARAMS]) -> usize {
        if let Some((off, count)) = self.layout.slot(id) {
            out[..count].copy_from_slice(&x[off..off + count]);
            return count;
        }
        if let Some(entity) = self.sketch.entity(id) {
            let count = entity.param_count();
            entity.kind.write_params(&mut out[..count]);
            return count;
        }
        0
    }

    fn line(&self, id: EntityId, x: &[f64]) -> Option<[f64; 4]> {
        let mut buf = [0.0; MAX_PARAMS];
        let n = self.params(id, x, &mut buf);
        match self.sketch.entity(id)?.kind {
            EntityKind::Line { .. } if n == 4 => Some([buf[0], buf[1], buf[2], buf[3]]),
            _ => None,
        }
    }

    fn circle(&self, id: EntityId, x: &[f64]) -> Option<[f64; 3]> {
        let mut buf = [0.0; MAX_PARAMS];
        let n = self.params(id, x, &mut buf);
        match self.sketch.entity(id)?.kind {
            EntityKind::Circle { .. } if n == 3 => Some([buf[0], buf[1], buf[2]]),
            _ => None,
        }
    }

    fn arc(&self, id: EntityId, x: &[f64]) -> Option<[f64; 5]> {
        let mut buf = [0.0; MAX_PARAMS];
        let n = self.params(id, x, &mut buf);
        match self.sketch.entity(id)?.kind {
            EntityKind::Arc { .. } if n == 5 => Some([buf[0], buf[1], buf[2], buf[3], buf[4]]),
            _ => None,
        }
    }

    /// Resolves a [`PointRef`] to a 2D point at the current `x`. The point
    /// is computed from the entity's *current* parameters (from `x` for
    /// free entities, stored constants for grounded ones), not the stored
    /// kind — otherwise finite-difference derivatives would vanish.
    fn resolve(&self, pr: &PointRef, x: &[f64]) -> Option<[f64; 2]> {
        let entity = self.sketch.entity(pr.entity)?;
        let mut buf = [0.0; MAX_PARAMS];
        let n = self.params(pr.entity, x, &mut buf);
        let current = entity.kind.read_params(&buf[..n]);
        resolve_point_ref(&current, pr)
    }

    /// Appends one constraint's residual rows to `out`. Returns the number
    /// of rows appended. Returns `0` for constraints with no rows
    /// (`Fixed`), and appends nothing (leaving `out` unchanged) if the
    /// constraint references missing/incompatible entities — such a system
    /// is rejected before solving, so this is a defensive path.
    fn push_residuals(&self, c: &Constraint, x: &[f64], out: &mut Vec<f64>) -> usize {
        let before = out.len();
        match &c.kind {
            ConstraintKind::Coincident { a, b } => {
                if let (Some(pa), Some(pb)) = (self.resolve(a, x), self.resolve(b, x)) {
                    out.push(pa[0] - pb[0]);
                    out.push(pa[1] - pb[1]);
                }
            }
            ConstraintKind::Horizontal { line } => {
                if let Some(l) = self.line(*line, x) {
                    out.push(l[3] - l[1]); // y2 - y1
                }
            }
            ConstraintKind::Vertical { line } => {
                if let Some(l) = self.line(*line, x) {
                    out.push(l[2] - l[0]); // x2 - x1
                }
            }
            ConstraintKind::Parallel { a, b } => {
                if let (Some(l1), Some(l2)) = (self.line(*a, x), self.line(*b, x)) {
                    let d1 = [l1[2] - l1[0], l1[3] - l1[1]];
                    let d2 = [l2[2] - l2[0], l2[3] - l2[1]];
                    out.push(math::cross(d1, d2));
                }
            }
            ConstraintKind::Perpendicular { a, b } => {
                if let (Some(l1), Some(l2)) = (self.line(*a, x), self.line(*b, x)) {
                    let d1 = [l1[2] - l1[0], l1[3] - l1[1]];
                    let d2 = [l2[2] - l2[0], l2[3] - l2[1]];
                    out.push(math::dot(d1, d2));
                }
            }
            ConstraintKind::Tangent { a, b } => {
                // Squared form (smooth, both sides): see module docs.
                let ka = self.sketch.entity(*a).map(|e| e.kind);
                let kb = self.sketch.entity(*b).map(|e| e.kind);
                if let (Some(ka), Some(kb)) = (ka, kb) {
                    let res = match (ka, kb) {
                        (EntityKind::Line { .. }, _) => self.tangent_line_circle(*a, *b, x),
                        (_, EntityKind::Line { .. }) => self.tangent_line_circle(*b, *a, x),
                        _ => self.tangent_circle_circle(*a, *b, x),
                    };
                    if let Some(v) = res {
                        out.push(v);
                    }
                }
            }
            ConstraintKind::Equal { a, b } => {
                let ka = self.sketch.entity(*a).map(|e| e.kind);
                let kb = self.sketch.entity(*b).map(|e| e.kind);
                if let (Some(ka), Some(kb)) = (ka, kb) {
                    let mag = |id: EntityId, kind: &EntityKind| -> Option<f64> {
                        match kind {
                            EntityKind::Line { .. } => {
                                let l = self.line(id, x)?;
                                Some(math::dist([l[0], l[1]], [l[2], l[3]]))
                            }
                            EntityKind::Circle { .. } | EntityKind::Arc { .. } => {
                                let c = self.circle_or_arc(id, x)?;
                                Some(c[2])
                            }
                            _ => None,
                        }
                    };
                    if let (Some(ma), Some(mb)) = (mag(*a, &ka), mag(*b, &kb)) {
                        out.push(ma - mb);
                    }
                }
            }
            ConstraintKind::Concentric { a, b } => {
                if let (Some(c1), Some(c2)) = (self.center_of(*a, x), self.center_of(*b, x)) {
                    out.push(c1[0] - c2[0]);
                    out.push(c1[1] - c2[1]);
                }
            }
            ConstraintKind::Symmetric { p1, p2, mirror } => {
                if let (Some(a), Some(b), Some(m)) = (
                    self.resolve(p1, x),
                    self.resolve(p2, x),
                    self.line(*mirror, x),
                ) {
                    let mid = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
                    // Row 1: midpoint lies on the mirror line.
                    out.push(math::signed_dist_point_line(
                        mid,
                        [m[0], m[1]],
                        [m[2], m[3]],
                    ));
                    // Row 2: segment perpendicular to the mirror direction.
                    let dir = [m[2] - m[0], m[3] - m[1]];
                    let seg = [b[0] - a[0], b[1] - a[1]];
                    out.push(math::dot(seg, dir));
                }
            }
            ConstraintKind::Midpoint { point, line } => {
                if let (Some(p), Some(l)) = (self.resolve(point, x), self.line(*line, x)) {
                    let mid = [(l[0] + l[2]) / 2.0, (l[1] + l[3]) / 2.0];
                    out.push(p[0] - mid[0]);
                    out.push(p[1] - mid[1]);
                }
            }
            ConstraintKind::PointOnCurve { point, curve } => {
                let kind = self.sketch.entity(*curve).map(|e| e.kind);
                if let (Some(p), Some(k)) = (self.resolve(point, x), kind) {
                    match k {
                        EntityKind::Line { .. } => {
                            if let Some(l) = self.line(*curve, x) {
                                out.push(math::signed_dist_point_line(
                                    p,
                                    [l[0], l[1]],
                                    [l[2], l[3]],
                                ));
                            }
                        }
                        EntityKind::Circle { .. } | EntityKind::Arc { .. } => {
                            if let Some(c) = self.circle_or_arc(*curve, x) {
                                out.push(math::dist(p, [c[0], c[1]]) - c[2]);
                            }
                        }
                        _ => {}
                    }
                }
            }
            ConstraintKind::Fixed { .. } => {
                // Grounding is structural: no residual rows.
            }
            ConstraintKind::Distance { a, b, value } => {
                if let (Some(pa), Some(pb)) = (self.resolve(a, x), self.resolve(b, x)) {
                    out.push(math::dist(pa, pb) - value);
                }
            }
            ConstraintKind::DistancePointLine { point, line, value } => {
                if let (Some(p), Some(l)) = (self.resolve(point, x), self.line(*line, x)) {
                    out.push(math::signed_dist_point_line(p, [l[0], l[1]], [l[2], l[3]]) - value);
                }
            }
            ConstraintKind::DistanceX { a, b, value } => {
                if let (Some(pa), Some(pb)) = (self.resolve(a, x), self.resolve(b, x)) {
                    out.push((pb[0] - pa[0]) - value);
                }
            }
            ConstraintKind::DistanceY { a, b, value } => {
                if let (Some(pa), Some(pb)) = (self.resolve(a, x), self.resolve(b, x)) {
                    out.push((pb[1] - pa[1]) - value);
                }
            }
            ConstraintKind::Radius { entity, value } => {
                if let Some(c) = self.circle_or_arc(*entity, x) {
                    out.push(c[2] - value);
                }
            }
            ConstraintKind::Diameter { entity, value } => {
                if let Some(c) = self.circle_or_arc(*entity, x) {
                    out.push(c[2] - value / 2.0);
                }
            }
            ConstraintKind::Angle { a, b, value } => {
                if let (Some(l1), Some(l2)) = (self.line(*a, x), self.line(*b, x)) {
                    let d1 = [l1[2] - l1[0], l1[3] - l1[1]];
                    let d2 = [l2[2] - l2[0], l2[3] - l2[1]];
                    let angle = math::signed_angle(d1, d2);
                    out.push(math::wrap_pi(angle - value));
                }
            }
        }
        out.len() - before
    }

    /// The center of a circle/arc entity, if any.
    fn center_of(&self, id: EntityId, x: &[f64]) -> Option<[f64; 2]> {
        let kind = self.sketch.entity(id)?.kind;
        match kind {
            EntityKind::Circle { .. } | EntityKind::Arc { .. } => {
                let c = self.circle_or_arc(id, x)?;
                Some([c[0], c[1]])
            }
            _ => None,
        }
    }

    /// `(cx, cy, r)` of a circle or arc entity at the current `x`.
    fn circle_or_arc(&self, id: EntityId, x: &[f64]) -> Option<[f64; 3]> {
        let kind = self.sketch.entity(id)?.kind;
        match kind {
            EntityKind::Circle { .. } => self.circle(id, x),
            EntityKind::Arc { .. } => {
                let a = self.arc(id, x)?;
                Some([a[0], a[1], a[2]])
            }
            _ => None,
        }
    }

    /// Tangency residual between a line and a circle/arc:
    /// `signed_dist(center, line)² − r²` (smooth, both sides).
    fn tangent_line_circle(&self, line_id: EntityId, curve_id: EntityId, x: &[f64]) -> Option<f64> {
        let l = self.line(line_id, x)?;
        let c = self.circle_or_arc(curve_id, x)?;
        let d = math::signed_dist_point_line([c[0], c[1]], [l[0], l[1]], [l[2], l[3]]);
        Some(d * d - c[2] * c[2])
    }

    /// Tangency residual between two circles/arcs (external tangency):
    /// `dist² − (r₁ + r₂)²`.
    fn tangent_circle_circle(&self, a: EntityId, b: EntityId, x: &[f64]) -> Option<f64> {
        let c1 = self.circle_or_arc(a, x)?;
        let c2 = self.circle_or_arc(b, x)?;
        let d2 = math::dist_sq([c1[0], c1[1]], [c2[0], c2[1]]);
        Some(d2 - (c1[2] + c2[2]) * (c1[2] + c2[2]))
    }

    /// Full residual vector at `x`.
    fn residuals(&self, x: &[f64]) -> Vec<f64> {
        let mut out = Vec::with_capacity(self.equation_count());
        for c in &self.sketch.constraints {
            self.push_residuals(c, x, &mut out);
        }
        out
    }

    /// Total residual row count (for allocation hints).
    fn equation_count(&self) -> usize {
        self.sketch
            .constraints
            .iter()
            .map(|c| constraint_row_count(&c.kind))
            .sum()
    }

    /// Dense Jacobian by central finite differences.
    fn jacobian(&self, x: &[f64]) -> Vec<Vec<f64>> {
        let n = x.len();
        let m = self.equation_count();
        let mut j = vec![vec![0.0f64; n]; m];
        if n == 0 || m == 0 {
            return j;
        }
        let h = self.options.fd_step;
        for col in 0..n {
            let step = h * x[col].abs().max(1.0);
            let mut xp = x.to_vec();
            xp[col] += step;
            let mut xm = x.to_vec();
            xm[col] -= step;
            let rp = self.residuals(&xp);
            let rm = self.residuals(&xm);
            for row in 0..m.min(rp.len()).min(rm.len()) {
                j[row][col] = (rp[row] - rm[row]) / (2.0 * step);
            }
        }
        j
    }

    /// Runs the LM iteration from `x0`, returning the run info.
    fn run(&self, x0: &[f64]) -> RunInfo {
        let n = x0.len();
        let mut x = x0.to_vec();
        let mut diagnostics = Vec::new();
        if n == 0 {
            // No free variables: the only question is whether the (constant)
            // residuals vanish.
            let r = self.residuals(&x);
            let max_r = r.iter().fold(0.0f64, |a, v| a.max(v.abs()));
            return RunInfo {
                x,
                iterations: 0,
                converged: max_r <= self.options.tol_residual,
                max_residual: max_r,
                stalled: false,
                diagnostics,
            };
        }

        let mut lambda = self.options.lambda0;
        let mut cost = 0.5 * self.residuals(&x).iter().map(|v| v * v).sum::<f64>();
        let mut stall = 0;
        let mut iterations_performed = 0;

        for iter in 0..self.options.max_iterations {
            iterations_performed = iter + 1;
            let r = self.residuals(&x);
            let max_r = r.iter().fold(0.0f64, |a, v| a.max(v.abs()));
            if max_r <= self.options.tol_residual {
                break;
            }
            if !r.iter().all(|v| v.is_finite()) || !x.iter().all(|v| v.is_finite()) {
                // Non-finite state: reject by growing damping.
                lambda *= 10.0;
                stall += 1;
                if lambda > 1e12 || stall >= self.options.stall_iterations * 4 {
                    diagnostics.push(
                        "solver encountered non-finite values and could not recover".to_string(),
                    );
                    break;
                }
                continue;
            }

            let j = self.jacobian(&x);
            let Some(delta) = normal_equation_step(&j, &r, lambda) else {
                lambda *= 10.0;
                stall += 1;
                if lambda > 1e12 {
                    diagnostics.push("normal equations became singular".to_string());
                    break;
                }
                continue;
            };

            let mut xn = x.clone();
            for (xi, di) in xn.iter_mut().zip(delta.iter()) {
                *xi += di;
            }
            if !xn.iter().all(|v| v.is_finite()) {
                lambda *= 10.0;
                stall += 1;
                continue;
            }

            let rn = self.residuals(&xn);
            let cost_n = 0.5 * rn.iter().map(|v| v * v).sum::<f64>();
            if cost_n.is_finite() && cost_n < cost {
                x = xn;
                cost = cost_n;
                lambda = (lambda / 3.0).max(1e-12);
                stall = 0;
            } else {
                lambda *= 10.0;
                stall += 1;
                if stall >= self.options.stall_iterations {
                    diagnostics
                        .push("solver stalled: constraints cannot be reduced further".to_string());
                    break;
                }
            }
        }

        // Final residual at the accepted point.
        let r = self.residuals(&x);
        let max_residual = r.iter().fold(0.0f64, |a, v| a.max(v.abs()));
        let converged = max_residual <= self.options.tol_residual;
        let stalled = !converged && stall >= self.options.stall_iterations;

        RunInfo {
            x,
            iterations: iterations_performed,
            converged,
            max_residual,
            stalled,
            diagnostics,
        }
    }
}

/// Number of residual rows a constraint kind contributes.
fn constraint_row_count(kind: &ConstraintKind) -> usize {
    match kind {
        ConstraintKind::Coincident { .. }
        | ConstraintKind::Concentric { .. }
        | ConstraintKind::Symmetric { .. }
        | ConstraintKind::Midpoint { .. } => 2,
        ConstraintKind::Fixed { .. } => 0,
        _ => 1,
    }
}

/// Solves the damped normal equations `(JᵀJ + λ·diag(JᵀJ) + εI) δ = −Jᵀr`.
/// Returns `None` if the system is singular even after damping.
fn normal_equation_step(j: &[Vec<f64>], r: &[f64], lambda: f64) -> Option<Vec<f64>> {
    let m = j.len();
    let n = j.first().map_or(0, |row| row.len());
    if n == 0 {
        return Some(Vec::new());
    }
    // A = JᵀJ, b = −Jᵀr.
    let mut a = vec![vec![0.0f64; n]; n];
    let mut b = vec![0.0f64; n];
    for i in 0..m.min(r.len()) {
        let row = &j[i];
        for p in 0..n {
            let jp = row[p];
            if jp == 0.0 {
                continue;
            }
            b[p] -= jp * r[i];
            for q in p..n {
                a[p][q] += jp * row[q];
            }
        }
    }
    // Symmetrize + Marquardt damping + tiny ridge for singularity.
    let mut max_diag = 0.0f64;
    for p in 0..n {
        for q in 0..p {
            a[p][q] = a[q][p];
        }
        max_diag = max_diag.max(a[p][p].abs());
    }
    let ridge = 1e-12 * (1.0 + max_diag);
    for (p, row) in a.iter_mut().enumerate() {
        let diag = row[p];
        row[p] += lambda * diag.abs() + ridge;
    }
    gauss_solve(&a, &b)
}

/// Gaussian elimination with partial pivoting. Returns `None` if the
/// matrix is (numerically) singular.
fn gauss_solve(a: &[Vec<f64>], b: &[f64]) -> Option<Vec<f64>> {
    let n = b.len();
    let mut a = a.to_vec();
    let mut b = b.to_vec();
    for col in 0..n {
        // Partial pivoting.
        let mut pivot = col;
        for row in col + 1..n {
            if a[row][col].abs() > a[pivot][col].abs() {
                pivot = row;
            }
        }
        if a[pivot][col].abs() < 1e-14 {
            return None;
        }
        a.swap(col, pivot);
        b.swap(col, pivot);
        let diag = a[col][col];
        for row in col + 1..n {
            let factor = a[row][col] / diag;
            if factor == 0.0 {
                continue;
            }
            for k in col..n {
                a[row][k] -= factor * a[col][k];
            }
            b[row] -= factor * b[col];
        }
    }
    // Back substitution.
    let mut x = vec![0.0; n];
    for row in (0..n).rev() {
        let mut sum = b[row];
        for k in row + 1..n {
            sum -= a[row][k] * x[k];
        }
        x[row] = sum / a[row][row];
        if !x[row].is_finite() {
            return None;
        }
    }
    Some(x)
}

/// Numerical rank of `j` via Gaussian elimination with partial pivoting.
/// A pivot counts as independent only when `|pivot| > tol_rank · max|J|`.
fn matrix_rank(j: &[Vec<f64>], tol_rank: f64) -> usize {
    if j.is_empty() || j[0].is_empty() {
        return 0;
    }
    let mut a = j.to_vec();
    let rows = a.len();
    let cols = a[0].len();
    let max_abs = a
        .iter()
        .flat_map(|row| row.iter())
        .fold(0.0f64, |acc, v| acc.max(v.abs()));
    let tol = tol_rank * max_abs;
    let mut rank = 0;
    let mut row = 0;
    for col in 0..cols {
        if row >= rows {
            break;
        }
        // Find pivot.
        let mut pivot = row;
        for r in row + 1..rows {
            if a[r][col].abs() > a[pivot][col].abs() {
                pivot = r;
            }
        }
        if a[pivot][col].abs() <= tol {
            continue; // dependent column
        }
        a.swap(row, pivot);
        let diag = a[row][col];
        for r in row + 1..rows {
            let factor = a[r][col] / diag;
            if factor == 0.0 {
                continue;
            }
            for k in col..cols {
                a[r][k] -= factor * a[row][k];
            }
        }
        rank += 1;
        row += 1;
    }
    rank
}

// ---------------------------------------------------------------------------
// Public entry point
// ---------------------------------------------------------------------------

/// Solves `sketch` in place and returns a structured report.
///
/// Grounded (fixed) entities are excluded from the variable set; every
/// other entity's parameters are adjusted to satisfy the constraint
/// system. The write-back is verified finite before it touches the sketch:
/// a failed solve leaves the sketch's geometry at its last (unsolved)
/// state and reports the outcome honestly — it never fabricates geometry.
pub fn solve(sketch: &mut Sketch, options: &SolverOptions) -> Result<SolveReport, SketchError> {
    sketch.validate_structural()?;

    let grounded = sketch.grounded_entities();
    let layout = VariableLayout::build(sketch, &grounded);

    let info = {
        let solver = Solver::new(sketch, &layout, options.clone());
        let x0 = layout.pack(sketch);
        solver.run(&x0)
    };

    // Verify finiteness before write-back (no NaN/Inf escapes).
    if !info.x.iter().all(|v| v.is_finite()) {
        return Ok(SolveReport {
            state: SolverState::FailedToConverge,
            dof: layout.total(),
            variables: layout.total(),
            equations: equation_count(sketch),
            iterations: info.iterations,
            max_residual: f64::INFINITY,
            redundant: 0,
            conflicting: Vec::new(),
            diagnostics: vec![
                "solver produced non-finite geometry; the sketch was left unsolved".to_string(),
            ],
        });
    }

    layout.unpack(&info.x, sketch);

    // Rank / DOF / redundancy at the solution.
    let solver = Solver::new(sketch, &layout, options.clone());
    let j = solver.jacobian(&info.x);
    let rank = matrix_rank(&j, options.tol_rank);
    let equations = equation_count(sketch);
    let dof = layout.total().saturating_sub(rank);
    let redundant = equations.saturating_sub(rank);

    let final_r = solver.residuals(&info.x);
    let conflicting = conflicting_constraints(sketch, &final_r, options.tol_residual);

    let mut diagnostics = info.diagnostics.clone();
    if sketch.entities.is_empty() {
        diagnostics.push("sketch contains no geometry".to_string());
    }

    let state = if info.converged {
        if dof > 0 {
            SolverState::UnderConstrained(dof)
        } else {
            // dof == 0: fully determined. Any redundancy is reported via
            // `redundant` and a diagnostic — a consistent over-determined
            // system (e.g. a 3-point arc) is solved, not a failure. See
            // ADR-0006.
            SolverState::Solved
        }
    } else if info.stalled || !conflicting.is_empty() || rank == layout.total() {
        // Contradictory: the solver stalled or constraints remain
        // unsatisfied at a full-rank system — they cannot all be met.
        SolverState::OverConstrained
    } else {
        SolverState::FailedToConverge
    };

    if matches!(state, SolverState::OverConstrained) {
        if conflicting.is_empty() {
            diagnostics.push(
                "constraints are contradictory: the over-determined system cannot be satisfied"
                    .to_string(),
            );
        } else {
            diagnostics.push(format!(
                "{} constraint(s) remain unsatisfied (contradiction)",
                conflicting.len()
            ));
        }
    } else if info.converged && dof == 0 && redundant > 0 {
        diagnostics.push(format!(
            "{redundant} redundant equation(s): the sketch is fully determined but over-defined (consistent)"
        ));
    }

    Ok(SolveReport {
        state,
        dof,
        variables: layout.total(),
        equations,
        iterations: info.iterations,
        max_residual: info.max_residual,
        redundant,
        conflicting,
        diagnostics,
    })
}

/// Total residual rows across all constraints.
fn equation_count(sketch: &Sketch) -> usize {
    sketch
        .constraints
        .iter()
        .map(|c| constraint_row_count(&c.kind))
        .sum()
}

/// Identifies constraints whose residual rows remain significant at the
/// final point (a contradiction signature).
fn conflicting_constraints(sketch: &Sketch, final_r: &[f64], tol: f64) -> Vec<ConstraintId> {
    let mut out = Vec::new();
    let mut offset = 0;
    for c in &sketch.constraints {
        let rows = constraint_row_count(&c.kind);
        if rows > 0 {
            let significant = final_r
                .get(offset..offset + rows)
                .map(|seg| seg.iter().any(|v| v.abs() > tol * 1e3))
                .unwrap_or(false);
            if significant {
                out.push(c.id);
            }
        }
        offset += rows;
    }
    out
}
