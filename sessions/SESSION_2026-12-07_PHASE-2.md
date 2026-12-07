# SESSION_2026-12-07_PHASE-2.md — Phase 2: Parametric Sketching (Rust side complete)

## Session identification

| Field | Value |
|---|---|
| Date | 2026-12-07 |
| Phase | 2 — Parametric Sketching |
| Session | 1 (first Phase 2 session) |
| Branch | `main` |
| Base commit | `401a7c3` (Phase 1 documentation) |
| Objective | Implement the Phase 2 sketching engine (`forge-sketch`) and integrate it into the document model; leave the repo green and a clean handoff for the WASM/UI session. |
| Outcome | **Rust side of Phase 2 complete and green.** WASM API, sketch UI, E2E, perf, and phase-doc AC evaluation remain (next session). |

> **Read this first if continuing:** the engine and its document-model
> integration are done, fully tested, and committed to disk (uncommitted in
> git — see §7). The next session wires `forge-sketch` into `forge-wasm`,
> builds the sketch UI, and finishes Phase 2. §6 has exact steps.

---

## Work completed

### 1. New crate `crates/forge-sketch` (the 2D sketch engine)

Registered in the workspace root `Cargo.toml`. Deps: `serde`, `thiserror`,
`uuid`; dev-dep `serde_json`. Nine modules:

| Module | Contents |
|---|---|
| `id.rs` | `SketchId`, `EntityId`, `ConstraintId` (UUID-backed, `Serialize`/`Deserialize`, never reused). |
| `plane.rs` | `SketchPlane { Top, Front, Right }` with `to_world([u,v]) -> [x,y,z]` and `from_world`. Top `(u,v,0)`, Front `(u,0,v)`, Right `(0,u,v)`. |
| `math.rs` | `wrap_pi`, `signed_angle`, small vector/geometry helpers. |
| `error.rs` | `SketchError` / `SketchErrorKind` (structured; `invalid_input`, `not_found`, `validation`, `programming`). |
| `geometry.rs` | `Entity { id, kind, construction }`, `EntityKind`, `CurvePoint`, `PointRef`. |
| `constraints.rs` | `Constraint { id, kind }`, `ConstraintKind` (19 variants). |
| `sketch.rs` | `Sketch` aggregate + all mutation/solve methods. |
| `solver.rs` | `SolverOptions`, `SolverState`, `SolveReport`, `VariableLayout`, `Solver`, `solve()`, LM step, rank. |
| `lib.rs` | Re-exports. |

**`EntityKind`** (named-field variants; params in mm / radians):
- `Point { x, y }` — 2 DOF (standalone anchor; documented expansion, needed for point-based dimensions).
- `Line { x1, y1, x2, y2 }` — 4 DOF.
- `Circle { cx, cy, r }` — 3 DOF (`r > 0`).
- `Arc { cx, cy, r, start, end }` — 5 DOF (`r > 0`; CCW from `start` to `end`).
- `Entity::new(kind, construction)`; construction geometry participates in
  solving but is never consumed by downstream features.

**`ConstraintKind`** — 19 variants (12 geometric + 7 dimensional):
- Geometric: `Coincident`, `Horizontal`, `Vertical`, `Parallel`,
  `Perpendicular`, `Tangent`, `Equal`, `Concentric`, `Symmetric`,
  `Midpoint`, `PointOnCurve`, `Fixed`.
- Dimensional: `Distance`, `DistancePointLine`, `DistanceX`, `DistanceY`,
  `Radius`, `Diameter`, `Angle`.

**`Sketch` public API** (`sketch.rs`):
```text
Sketch::new(plane: SketchPlane) -> Sketch
entity(id) -> Option<&Entity>;  entity_mut(id) -> Option<&mut Entity>
constraint(id) -> Option<&Constraint>
add_entity(entity) -> Result<(), SketchError>
remove_entity(id) -> Result<(), SketchError>
add_constraint(constraint) -> Result<(), SketchError>
remove_constraint(id) -> Result<(), SketchError>
set_dimension_value(id, value: f64) -> Result<(), SketchError>
move_entity(id, params: &[f64], options: &SolverOptions) -> Result<SolveReport, SketchError>
grounded_entities() -> HashSet<EntityId>;  is_grounded(id) -> bool
validate() -> Result<(), SketchError>;  validate_structural() -> Result<(), SketchError>
solve() -> Result<SolveReport, SketchError>;  solve_with(options) -> Result<SolveReport, SketchError>
```
`move_entity` rejects grounded entities (`invalid_input`).

**Solver** (`solver.rs`):
- `SolverOptions { max_iterations: 200, tol_residual: 1e-9, tol_rank: 1e-7, fd_step: 1e-6, stall_iterations: 8, lambda0: 1e-3 }` (all `pub`).
- `SolverState`: `Solved`, `UnderConstrained(usize)`, `OverConstrained`, `FailedToConverge`; `label() -> String`, `is_geometry_valid() -> bool`.
- `SolveReport`: `state`, `dof`, `variables`, `equations`, `iterations`, `max_residual`, `redundant`, `conflicting: Vec<ConstraintId>`, `diagnostics: Vec<String>` (all `pub`).
- `VariableLayout::build(sketch, grounded)`, `.total()`, `.slot(id)`, `.pack(sketch)`, `.unpack(x, sketch)`.
- Free fn `solve(sketch, options) -> Result<SolveReport, SketchError>`.

**Solver algorithm (ADR-0006):** in-house Levenberg–Marquardt. Grounding
(`Fixed`) removes an entity from the variable set (constants, **zero**
residual rows). Dense central-finite-difference Jacobian
(`step = fd_step · max(1,|xⱼ|)`). Damped normal equations
`(JᵀJ + λ·diag(JᵀJ) + εI)δ = −Jᵀr`. DOF is **rank-based**:
`dof = n_vars − rank(J)`, `redundant = n_equations − rank(J)`, rank via
Gaussian elimination with partial pivoting.

**State semantics (ADR-0006, "Option B"):**
- Converged + `dof > 0` → `UnderConstrained(dof)`.
- Converged + `dof == 0` → **`Solved`** even when `redundant > 0`
  (redundancy surfaced via `redundant` + a diagnostic, never silent).
- Not converged + contradictory (stalled / `conflicting` non-empty /
  full-rank) → `OverConstrained` (geometry invalid).
- Otherwise → `FailedToConverge`.
- Rationale: `SKETCH_SOLVER.md` defines `OverConstrained(conflicts)` and
  "contradictory systems return structured failures"; a natural 3-point arc
  is rank-redundant but consistent and must be usable (`Solved`), not a
  failure.

### 2. Two real solver bugs found and fixed (do not reintroduce)

1. **Zero Jacobian.** `Solver::resolve` resolved `PointRef`s against the
   *stored* `entity.kind` instead of reconstructing the current kind from the
   packed parameters. Finite differences therefore vanished and `J` was all
   zeros → wrong rank/DOF (e.g. a square reported `UnderConstrained(12)`).
   **Fix:** reconstruct the current `EntityKind` from the parameter buffer
   before resolving point references.
2. **False convergence.** The max-residual fold was
   `r.iter().fold(0.0, |a, v| a.abs().max(*v))` — it compared `|acc|` against
   the *signed* `v`, so negative residuals (e.g. circle radius residual
   `1 − 7 = −6`) were dropped and `max_residual` stayed `0`, making the
   solver "converge" instantly on unsolved systems. **Fix:** fold on
   `|residual|` — `|a, v| a.max(v.abs())` — at all three sites (the `n == 0`
   early return, the in-loop check, and the final residual).

### 3. Document-model integration (`forge-doc`, `forge-features`)

- `FeatureKind` gained `Sketch(forge_sketch::Sketch)`. **`Copy` was dropped
  from the `FeatureKind` derive** (Sketch owns `Vec`s). Verified safe: all
  existing matches are on `&feature.kind`; nothing copies a `FeatureKind` by
  value; `forge-wasm` does not reference `FeatureKind`.
- `Feature::validate_parameters` calls `sketch.validate_structural()` and
  maps errors to `DocError::invalid_document`.
- `Document::add_sketch_feature(sketch) -> FeatureId` — infallible,
  auto-names "Sketch n" independently of other features.
- `PartStudio::validate` body-output invariant relaxed to
  `feature.outputs.is_empty() && !matches!(feature.kind, FeatureKind::Sketch(_))`
  (a sketch legitimately has no output bodies).
- `forge-doc/src/persistence.rs`: generic save/load round-trips the new
  variant automatically. `SUPPORTED_FORMAT_VERSION` stays **1** (additive
  serde variant); `MIGRATIONS` unchanged (`&[]`).
- `forge-features`: `build_feature` now returns
  `Result<Option<SolidHandle>, FeatureError>`; `FeatureKind::Sketch(_) =>
  Ok(None)`. `evaluate` skips `None` (`let Some(handle) = … else { continue }`)
  — a sketch never fabricates a solid.

### 4. Tests added (all green)

- `crates/forge-sketch/tests/golden.rs` — **20** golden tests (squares,
  triangles, circles, arcs, grounded geometry, redundant-but-consistent
  systems, contradictory systems, dimensional drivers, etc.).
- `crates/forge-sketch/tests/property.rs` — **4** property tests
  (seeded random sketches: no NaN/Inf + report invariants; determinism;
  contradiction detection; redundant-but-consistent solves to `Solved`).
- `crates/forge-sketch/tests/serialization.rs` — **7** round-trip tests
  (empty sketch, all entity kinds × 3 planes, all 19 constraint kinds,
  plane variants, `SolveReport`, stability, id preservation).
- `crates/forge-doc` — +6 tests (sketch feature add/auto-name/mixed-with-
  bodies/remove/corrupt-sketch validation; persistence round-trip of a
  *solved* sketch).
- `crates/forge-features` — +2 tests (sketch → no bodies; sketch-only
  document evaluates to no bodies).

### 5. Documentation / ADR

- **ADR-0006** written and indexed
  (`docs/decisions/ADR-0006-sketch-solver-approach.md`): in-house LM,
  rank-based DOF, conflict-only `OverConstrained`.
- `ADR_INDEX.md`, `CHANGELOG.md`, `KNOWN_LIMITATIONS.md` (KL-008 forward
  incompatibility; sketch-solver risk marked addressed), `PROJECT_STATUS.md`
  (Phase 2 IN PROGRESS), `ARCHITECTURE.md` (workspace table, Sketch domain
  object, implementation state) all updated.

---

## Verification (exact results)

Run from the repo root with `export PATH="$HOME/.cargo/bin:$PATH"`:

| Command | Result |
|---|---|
| `cargo test --workspace` | **116 passed, 0 failed** |
| `cargo fmt --all -- --check` | clean |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean (only transitive future-incompat notes for `nom v3.2.1`, `quick-xml v0.22.0`) |

Test breakdown (116 total):
- `forge-sketch`: 26 unit + 20 golden + 4 property + 7 serialization = **57**
- `forge-doc`: 23 lib + 9 invariants + 5 persistence = **37**
- `forge-features`: **6**
- `forge-demo`: **6**; `forge-kernel-truck`: **10**; `forge-kernel`/`forge-wasm`: 0

> WASM build and browser/E2E were **not** run this session (no WASM/UI work
> yet). The next session must run `wasm32-unknown-unknown` build + Playwright
> after wiring the sketch commands and UI.

---

## Current implementation state

**Works (verified):**
- The full sketch engine: entities, 19 constraint kinds, LM solver,
  rank-based DOF/redundancy/contradiction reporting, grounding, planes,
  structural validation, serde persistence.
- Document-model integration: a `Sketch` can be added to a Part Studio as a
  feature, validated, persisted, round-tripped, and evaluated (to no solid).
- All 116 Rust tests, fmt, clippy.

**Incomplete / not started:**
- `forge-wasm`: no sketch commands yet (the UI cannot reach the engine).
- `web/`: no sketch UI (mode, tools, constraints, dimensions, DOF/state
  display, drag re-solve, snap hints).
- E2E: no sketch tests.
- Performance: sketch-solve budget (< 16 ms / ≤ 50 entities) not measured.
- Phase docs: `docs/phases/PHASE_2.md` AC-2.1…AC-2.7 not yet evaluated;
  `ROADMAP.md` status table not updated; `TESTING.md`/`DEVELOPMENT_SETUP.md`
  not updated for sketches.

---

## Outstanding work (Phase 2 remainder — for the next session)

1. **WASM API** (`crates/forge-wasm/src/lib.rs`, 587 lines today).
2. **Sketch UI** (`web/src/`).
3. **E2E** (`web/e2e/app.spec.ts`).
4. **Performance measurement** (sketch solve < 16 ms / ≤ 50 entities).
5. **Phase docs + AC evaluation** (`PHASE_2.md`, `ROADMAP.md`, `TESTING.md`,
   `DEVELOPMENT_SETUP.md`), then the Phase Completion Protocol.

---

## Exact continuation instructions (prioritized)

### Step 1 — WASM sketch commands (`crates/forge-wasm/src/lib.rs`)

Follow the existing `Engine` pattern (methods take `&str`/`String` so they
are natively testable without a browser; structured errors serialize via
`Serializer::json_compatible()` — see CHANGELOG Phase 1 "Fixed"). Add sketch
commands to the `Engine`, each returning a JSON object
`{ "document": <Document JSON>, "solve": <SolveReport|null> }`:

| Command | Behavior |
|---|---|
| `create_sketch(plane)` | `Document::add_sketch_feature(Sketch::new(plane))`; `solve: null`. |
| `add_sketch_entity(studio, sketch, kind, params, construction)` | push entity onto the sketch; re-solve; return report. |
| `delete_sketch_entity(…, entity_id)` | remove entity (+ dependent constraints); re-solve. |
| `add_sketch_constraint(…, kind)` | push constraint; re-solve. |
| `delete_sketch_constraint(…, constraint_id)` | remove; re-solve. |
| `set_sketch_dimension(…, constraint_id, value)` | `set_dimension_value`; re-solve. |
| `move_sketch_entity(…, entity_id, params)` | `move_entity`; re-solve. |
| `sketch_report(…, sketch)` | `sketch.solve()`; return report (no mutation). |

- Access the sketch through the feature: locate the `Feature` by id, then
  `FeatureKind::Sketch(s)` → `&mut s`. (You may need a helper on `Document`/
  `PartStudio` to get `&mut Sketch` by feature id — add one if missing.)
- `solve` is `null` for `create_sketch` (no geometry yet) and for commands
  that only mutate structure without solving, if you choose; otherwise always
  populate it from the latest `SolveReport`.
- **Add native unit tests** in `forge-wasm` (the `Engine` is testable
  headlessly): create a sketch, add a grounded line + a dimension, assert the
  returned `solve.state`/`dof` and that the document JSON contains the sketch.
- Verify: `cargo test -p forge-wasm`, then `cargo test --workspace`
  (expect > 116), `cargo fmt --all -- --check`,
  `cargo clippy --workspace --all-targets -- -D warnings`.
- Then build for WASM: `cargo build -p forge-wasm --target wasm32-unknown-unknown
  --release` and regenerate the wasm-bindgen output per the existing
  `scripts/` build flow (check `web/` build script / `scripts/` for the exact
  `wasm-bindgen` invocation used in Phase 1).

### Step 2 — Sketch UI (`web/src/`)

- `types.ts`: add TS mirrors of `Sketch`, `Entity`/`EntityKind`,
  `Constraint`/`ConstraintKind`, `SketchPlane`, `SolveReport`, `SolverState`
  (match the Rust shapes above; `SolveReport` fields are all public).
- `engine.ts`: thin wrappers over the new `Engine` sketch commands.
- `App.tsx` / `components/`: a sketch mode + tool palette (line, circle, arc,
  point; construction toggle), constraint tools, dimension entry, and a
  DOF/state readout driven by `SolveReport` (`state`, `dof`, `redundant`,
  `conflicting`, `diagnostics`). Render `SolverState::label()`.
- `viewport/`: draw sketch entities on the active plane (Top maps to the XZ
  plane; the Viewport root group is rotated −90° about X — see Phase 1
  handoff / `viewport/controls.ts`). Support drag-to-move via
  `move_sketch_entity` (re-solve on drag end) and snap hints.
- `test-hooks.ts`: extend `window.__forge` with sketch hooks for E2E
  (create sketch, add entity/constraint, read report).
- `persistence.ts`: sketches round-trip automatically (generic document
  JSON); no format change needed.
- Verify: `npm run build` (with Node 20 first on PATH — `~/.local/node20/bin`),
  then manual browser check.

### Step 3 — E2E (`web/e2e/app.spec.ts`)

Add Playwright tests (ADR-0005; Node 20.18.1 at `~/.local/node20`, chromium
headless shell + SwiftShader): create a sketch, add a grounded line + a
dimension, assert the DOF/state readout updates and the geometry renders.
Route all mutations through the existing `fx` wrappers (React settle step).
Run per the existing `web/` test script.

### Step 4 — Performance (`docs/architecture/PERFORMANCE.md` budget)

Measure sketch solve time for ≤ 50 entities; budget **< 16 ms** (one 60 fps
frame). Add a native benchmark/test in `forge-sketch` if useful (the solver is
headless). Record the measured number in the phase doc + handoff. Note
SwiftShader is irrelevant here (solve is pure Rust/CPU).

### Step 5 — Phase docs + completion

- Evaluate **every** AC in `docs/phases/PHASE_2.md` (AC-2.1…AC-2.7) as
  PASS / FAIL / NOT TESTED — never mark untested as passing.
- Update `ROADMAP.md` (status table), `TESTING.md`, `DEVELOPMENT_SETUP.md`.
- Follow the Phase Completion Protocol in `docs/development/SESSION_PROTOCOL.md`
  (§9 of AGENTS.md): set `PROJECT_STATUS.md` to the closed-phase block, write
  the final handoff, commit with a descriptive message, then **STOP** (no
  Phase 3 work).

### Key files for continuation

- `crates/forge-sketch/src/{sketch,solver,geometry,constraints,plane}.rs` —
  engine API (signatures captured in §1 above).
- `crates/forge-wasm/src/lib.rs` — add sketch commands (587 lines today).
- `crates/forge-doc/src/{document,feature,persistence}.rs` — sketch feature
  access + persistence (already integrated).
- `web/src/{App.tsx,engine.ts,types.ts,test-hooks.ts}`,
  `web/src/viewport/{Viewport.tsx,controls.ts}`, `web/e2e/app.spec.ts`.
- `docs/phases/PHASE_2.md`, `docs/architecture/SKETCH_SOLVER.md`,
  `docs/architecture/PERFORMANCE.md`,
  `docs/decisions/ADR-0006-sketch-solver-approach.md`.

---

## Git state

- Branch: `main`. Base commit: `401a7c3` (Phase 1 documentation).
- **Working tree: dirty — all Phase 2 work is uncommitted** (intentionally;
  commit only when explicitly asked, and ideally at Phase 2 completion per
  the Phase Completion Protocol).
- Uncommitted changes:
  - `M Cargo.toml`, `M Cargo.lock` (workspace member `forge-sketch`).
  - `?? crates/forge-sketch/` (new crate — 9 source modules + 3 test files
    + `Cargo.toml`).
  - `M crates/forge-doc/Cargo.toml`, `M crates/forge-doc/src/document.rs`,
    `M crates/forge-doc/src/feature.rs`, `M crates/forge-doc/src/persistence.rs`.
  - `M crates/forge-features/Cargo.toml`, `M crates/forge-features/src/lib.rs`.
  - `M docs/decisions/ADR_INDEX.md`, `?? docs/decisions/ADR-0006-sketch-solver-approach.md`.
  - `M CHANGELOG.md`, `M KNOWN_LIMITATIONS.md`, `M PROJECT_STATUS.md`,
    `M ARCHITECTURE.md`.
- Re-verify before continuing: `git status`, `git log --oneline -5`,
  `cargo test --workspace` (expect 116 passing).