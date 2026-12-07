# ADR-0006: Sketch solver approach — in-house Levenberg–Marquardt with rank-based DOF and conflict-only `OverConstrained`

- **Status:** Accepted
- **Date:** 2026-12-07
- **Phase:** 2 (Parametric Sketching)
- **Deciders:** ForgeCAD engineering (Phase 2 session)

## Context

Phase 2 requires a genuine 2D constraint solver for parametric sketches:
given sketch entities (points, lines, circles, arcs) and a constraint system
(geometric + dimensional), compute solved geometry, report degrees of freedom
(DOF) honestly, and never fabricate geometry
(`SKETCH_SOLVER.md` §1–§4, `PHASE_2.md`).

`SKETCH_SOLVER.md` §7 left two decisions open for Phase 2:

1. **Solver library vs. in-house.**
2. The precise meaning of the solver states
   `Solved | UnderConstrained(n) | OverConstrained | FailedToConverge`,
   especially how *redundant* (over-determined but consistent) systems relate
   to *contradictory* (inconsistent) ones.

The Phase 2 implementation (`crates/forge-sketch`) had to resolve both. This
ADR records the binding choices.

## Decision

### 1. In-house Levenberg–Marquardt solver

The solver is implemented in-house in `forge-sketch` (`src/solver.rs`); no
external solver crate is used.

- **Variables:** every non-grounded entity's parameters, packed contiguously
  into a vector `x`. Grounding (`Fixed`) removes an entity from the variable
  set entirely — its parameters are constants and contribute **zero**
  residual rows.
- **Residuals:** one row per constraint equation (2 for point-pair
  constraints, 1 for scalar constraints, 0 for `Fixed`). Tangency uses the
  smooth squared form `signed_dist² − r²`; angles use `wrap_pi`.
- **Jacobian:** dense, by central finite differences with step
  `fd_step · max(1, |xⱼ|)`.
- **Step:** damped normal equations `(JᵀJ + λ·diag(JᵀJ) + εI) δ = −Jᵀr`,
  with Marquardt damping and an accept/reject cost test.
- **DOF analysis (rank-based, never count-based):**
  - `dof = n_vars − rank(J)`
  - `redundant = n_equations − rank(J)`
  - `rank(J)` via Gaussian elimination with partial pivoting and a relative
    pivot tolerance (`tol_rank · max|J|`).

### 2. State semantics — `OverConstrained` means *contradiction*, not redundancy

The solve state is classified as follows:

| Condition | State | Geometry valid? |
|---|---|---|
| Converged, `dof > 0` | `UnderConstrained(dof)` | yes |
| Converged, `dof == 0` (redundant or not) | `Solved` | yes |
| Not converged, contradictory (stalled / `conflicting` non-empty / full-rank) | `OverConstrained` | **no** |
| Not converged, numerical (no detectable contradiction) | `FailedToConverge` | **no** |

A **redundant-but-consistent** system (converged, `dof == 0`,
`redundant > 0`) is reported as **`Solved`**, with the redundancy surfaced via
`SolveReport.redundant` and a diagnostic — it is *over-determined but not a
failure*. `OverConstrained` is reserved for **contradictory** systems whose
constraints cannot all be satisfied; those report invalid geometry and never
present solved output.

### Rationale

- `SKETCH_SOLVER.md` §4 defines the state as `OverConstrained(conflicts)` —
  the state is tied to **conflicts** — and §4/§6 say "**contradictory**
  systems return structured failures." A redundant-but-consistent system has
  no conflicts (every constraint is simultaneously satisfiable), so it is not
  a failure.
- The natural way to define an arc — **three points** — is inherently
  rank-redundant in the `(cx, cy, r, start, end)` parameterization (three
  concyclic points give 6 coordinates for a 5-DOF entity). Treating that
  redundancy as a failure would make arcs effectively unusable. It is a
  parameterization artifact, not a user error.
- "Never partial silence" (`SKETCH_SOLVER.md` §6) is honored: redundancy is
  always surfaced (`redundant` field + diagnostic), and contradictions always
  produce a structured failure with the offending constraints identified in
  `conflicting`.
- DOF is honest and rank-based, exactly as `SKETCH_SOLVER.md` §4 requires
  ("do not equate the number of constraints with degrees of freedom").

## Consequences

- **Positive:** no new runtime dependencies; fully deterministic (LM has no
  random component — identical input ⇒ identical output, satisfying
  ADR-0004's "geometry derived, never stored" reproducibility); headless-
  testable; DOF/redundancy/contradiction all reported honestly; natural
  over-determined sketches (3-point arcs, redundant squares) work.
- **Negative / cost:** the finite-difference Jacobian is `O(n_vars ·
  n_equations)` residual evaluations per iteration. This is well within the
  Phase 2 budget (≤50 entities solving in < 16 ms, `PERFORMANCE.md`), but an
  analytic Jacobian or a sparse solver would be the optimization path if
  large sketches ever demand it.
- **Format:** `FeatureKind::Sketch` is an additive variant; `format_version`
  stays 1. Documents containing sketches cannot be read by pre-Phase-2 builds
  (forward incompatibility), recorded in `KNOWN_LIMITATIONS.md`.

## Alternatives considered

- **External solver crate** (e.g. `argmin`, `sprs`, a small dense-LM crate):
  rejected. It adds a dependency, and we would still need custom DOF/rank
  reporting and the conflict-vs-redundancy state semantics above. In-house LM
  fully meets `SKETCH_SOLVER.md` §4 and keeps the engine dependency-light.
- **Count-based DOF** (`n_constraints − n_variables`): rejected. It is wrong
  for redundant and coupled systems — exactly the trap
  `SKETCH_SOLVER.md` §4 warns against. Rank-based DOF is correct.
- **Redundant-but-consistent ⇒ `OverConstrained` (failure):** rejected. It
  would flag natural, fully-determined sketches (3-point arcs, a square with
  one extra dimension) as broken, contradict `OverConstrained(conflicts)`,
  and provide no benefit — the geometry is correct in those cases.
- **A distinct `SolvedWithRedundancy` state:** rejected. The spec defines
  exactly four states; redundancy is better expressed as a `SolveReport`
  field + diagnostic than as a new state.