# PHASE_0.md — Technical Foundation

- **Status:** NOT STARTED
- **Dependencies:** none (first phase)
- **Assigned session:** the session immediately following bootstrap

## 1. Objective

De-risk the entire ForgeCAD stack with a thin but real end-to-end vertical
slice: chosen kernel → Rust → WASM → browser → rendered B-rep solid, with
measured evidence. No product features.

## 2. Scope

### 2.1 Toolchain setup
- Install Rust stable toolchain + `wasm32-unknown-unknown` target.
- Record exact versions in `docs/development/DEVELOPMENT_SETUP.md`.
- Resolve KL-001 in `KNOWN_LIMITATIONS.md`.

### 2.2 Kernel evaluation (gate for everything after)
- Evaluate candidates per `docs/architecture/GEOMETRY_KERNEL.md` §1–2
  (OCCT-via-Rust-bindings first; alternatives as needed).
- For each viable candidate measure: WASM binary size (gzipped), browser
  load time, primitive creation, extrusion, boolean op timing, tessellation
  quality/speed, license.
- Write comparison table into this document (§7).
- **Create ADR-0003** recording the decision + measurements.

### 2.3 Rust workspace skeleton
- Create `crates/` workspace with at least: kernel adapter crate(s) + a
  demo binary/test harness. Full Phase 1 crate layout may be provisional.
- Native `cargo test` must pass (headless guarantee, AGENTS.md §3.9).

### 2.4 Demonstration slice (all via the chosen kernel, all real)
1. **B-rep creation:** create a solid box primitive; verify volume/area/
   topology programmatically (2×3×4 → V=24, A=52).
2. **Extrusion:** extrude a rectangular profile into a solid; verify
   analytically.
3. **Booleans:** union and difference of two overlapping solids; verify
   resulting volume analytically (e.g., two overlapping boxes with known
   intersection).
4. **Tessellation + rendering:** tessellate results, pass meshes over the
   WASM boundary, render in a minimal browser page with Three.js (orbit
   controls acceptable). This is a demo page, not the product UI.
5. **Error propagation demo:** trigger a failing boolean/invalid op and
   show a structured error surfaces (console/log) — proves §3 "never
   silently ignore geometry errors".

### 2.5 Benchmarks
- Record: WASM size, load time, timings for §2.4 ops (native + WASM where
  measurable) vs. budgets in `docs/architecture/PERFORMANCE.md` §1.

## 3. Implementation Tasks (checklist)

- [ ] Rust toolchain installed; versions recorded.
- [ ] Workspace created; `cargo test --workspace` green natively.
- [ ] Candidate evaluation table completed (§7).
- [ ] ADR-0003 written and accepted.
- [ ] Demo: box primitive + analytic verification tests.
- [ ] Demo: extrusion + analytic verification tests.
- [ ] Demo: booleans (union + difference) + analytic verification tests.
- [ ] WASM build of engine succeeds.
- [ ] Browser demo page renders tessellated solids (document how to run).
- [ ] Structured kernel-error path demonstrated.
- [ ] Benchmarks recorded (§7).
- [ ] Docs updated: DEVELOPMENT_SETUP, ARCHITECTURE (current state),
      KNOWN_LIMITATIONS (KL-001/2/3 resolved or updated), CHANGELOG.

## 4. Acceptance Criteria

| # | Criterion | Verification | Result |
|---|---|---|---|
| AC-0.1 | Rust toolchain + wasm target installed and recorded | `rustc --version`, target listed; recorded in DEVELOPMENT_SETUP.md | NOT TESTED |
| AC-0.2 | Kernel decision recorded as ADR-0003 with measured data | ADR file exists; table in §7 complete | NOT TESTED |
| AC-0.3 | B-rep box creation verified analytically in automated tests | `cargo test` passes with volume/area assertions | NOT TESTED |
| AC-0.4 | Extrusion verified analytically in automated tests | same | NOT TESTED |
| AC-0.5 | Boolean union + difference verified analytically | same | NOT TESTED |
| AC-0.6 | Engine compiles to WASM and runs in browser | scripted/recorded browser run; demo page loads and renders solids | NOT TESTED |
| AC-0.7 | Three.js renders kernel-tessellated meshes (no fake geometry) | demo page visually verified + code inspection | NOT TESTED |
| AC-0.8 | Kernel errors propagate as structured errors (demoed) | error path test + demo observation | NOT TESTED |
| AC-0.9 | Benchmarks recorded vs. budgets; any miss documented in KNOWN_LIMITATIONS | §7 tables + KNOWN_LIMITATIONS entries | NOT TESTED |
| AC-0.10 | All Rust tests pass headlessly (native) | `cargo test --workspace` output recorded in handoff | NOT TESTED |

## 5. Testing Requirements

- Native unit tests for every demo operation with analytic assertions.
- A repeatable documented command to build WASM + run the browser demo.
- No browser E2E framework yet (Phase 1); manual/recorded verification is
  acceptable here but must be documented step-by-step.

## 6. Out of Scope

- Product UI, documents, persistence, features, sketching.
- STEP support, measurements beyond volume/area sanity checks.
- Performance optimization beyond recording baseline numbers.

## 7. Evaluation & Results Record

*(Filled during Phase 0.)*

### Candidate comparison

| Candidate | Coverage (§1 must-haves) | WASM size (gzip) | Load time | Extrude | Boolean | License | Verdict |
|---|---|---|---|---|---|---|---|
| _TBD_ | | | | | | | |

### Benchmarks vs. budgets

| Metric | Budget | Measured | Pass? |
|---|---|---|---|
| WASM size (gzip) | ≤ 15 MB | | |
| Load→interactive (demo) | — (baseline) | | |
| Extrude (simple) | — (baseline) | | |
| Boolean (simple) | — (baseline) | | |

### Completion record

- Date: — · Session handoff: — · Commit: —