# PHASE_0.md — Technical Foundation

- **Status:** COMPLETE (2026-12-07)
- **Dependencies:** none (first phase)
- **Assigned session:** the session immediately following bootstrap
  (executed 2026-12-07; handoff `sessions/SESSION_2026-12-07_PHASE-0.md`)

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

- [x] Rust toolchain installed; versions recorded.
- [x] Workspace created; `cargo test --workspace` green natively.
- [x] Candidate evaluation table completed (§7).
- [x] ADR-0003 written and accepted.
- [x] Demo: box primitive + analytic verification tests.
- [x] Demo: extrusion + analytic verification tests.
- [x] Demo: booleans (union + difference) + analytic verification tests.
- [x] WASM build of engine succeeds.
- [x] Browser demo page renders tessellated solids (document how to run).
- [x] Structured kernel-error path demonstrated.
- [x] Benchmarks recorded (§7).
- [x] Docs updated: DEVELOPMENT_SETUP, ARCHITECTURE (current state),
      KNOWN_LIMITATIONS (KL-001/2/3 resolved or updated), CHANGELOG.

## 4. Acceptance Criteria

| # | Criterion | Verification | Result |
|---|---|---|---|
| AC-0.1 | Rust toolchain + wasm target installed and recorded | `rustc --version`, target listed; recorded in DEVELOPMENT_SETUP.md | PASS (rustc/cargo 1.100.1; targets in DEVELOPMENT_SETUP §1) |
| AC-0.2 | Kernel decision recorded as ADR-0003 with measured data | ADR file exists; table in §7 complete | PASS (`docs/decisions/ADR-0003-geometry-kernel-truck.md`; §7 below) |
| AC-0.3 | B-rep box creation verified analytically in automated tests | `cargo test` passes with volume/area assertions | PASS (`box_analytic`: V=24, A=52, faces=6) |
| AC-0.4 | Extrusion verified analytically in automated tests | same | PASS (`extrude_analytic`: V=60, A=94) |
| AC-0.5 | Boolean union + difference verified analytically | same | PASS (`booleans_analytic`: 1875 / 875 / intersection 125) |
| AC-0.6 | Engine compiles to WASM and runs in browser | scripted/recorded browser run; demo page loads and renders solids | PASS (headless FF 161 + geckodriver + Xvfb; wasm load 52–62 ms; screenshot `phase0-demo-render.png`) |
| AC-0.7 | Three.js renders kernel-tessellated meshes (no fake geometry) | demo page visually verified + code inspection | PASS (screenshot shows 6 kernel-tessellated solids; `kernel.tessellate` → `THREE.BufferAttribute` in `web/index.html`) |
| AC-0.8 | Kernel errors propagate as structured errors (demoed) | error path test + demo observation | PASS (4 adapter tests + `error_propagation_structured`; in-browser demo line `[invalid_input] make_box: …`; native harness prints 5 structured errors) |
| AC-0.9 | Benchmarks recorded vs. budgets; any miss documented in KNOWN_LIMITATIONS | §7 tables + KNOWN_LIMITATIONS entries | PASS (WASM 260,825 B gzipped browser-facing vs ≤ 15 MB; no budget missed) |
| AC-0.10 | All Rust tests pass headlessly (native) | `cargo test --workspace` output recorded in handoff | PASS (10 tests, 0 failed; recorded in handoff) |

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

*(Filled during Phase 0. Full analysis: `docs/decisions/ADR-0003-geometry-kernel-truck.md`.)*

### Candidate comparison

| Candidate | Coverage (§1 must-haves) | WASM size (gzip) | Load time | Extrude | Boolean | License | Verdict |
|---|---|---|---|---|---|---|---|
| truck family (truck-modeling 0.6.0, truck-shapeops 0.4.0) | B-rep solids, sweep extrude, `and`/`or`/`not` booleans, tessellation. Gaps: no fillet/chamfer/shell, no mass properties, edges not face-shared | **260,825 B gzipped** (1,112,109 B raw post-bindgen) | 52–62 ms wasm load; 209–301 ms first render (headless FF 161) | release harness 1.76 ms; debug probe 1.15 ms (box ×2) | debug probe 4.63 ms; release harness 2.63 ms (difference) | Apache-2.0 | **Selected for Phases 0–4** |
| cadrum 0.9.3 (OCCT bindings) | Full OCCT set (fillet/chamfer/shell, mass properties, STEP) | **Not buildable on this host** (4 verified failure chains, ADR-0003) | n/a | debug 1.01 ms | debug 15.18 ms | LGPL-2.1 (via OCCT) | Fallback; re-evaluation gate before Phase 5 |
| Custom / mesh-only | — | — | — | — | — | — | Rejected (AGENTS.md §3.3/§3.4) |

Analytic correctness on native probes: both candidates pass V=24/A=52 (box),
V=60 (extrude), 1875/875/125 (union/difference/intersection).

### Benchmarks vs. budgets

| Metric | Budget | Measured | Pass? |
|---|---|---|---|
| WASM size (gzip) | ≤ 15 MB (stretch ≤ 8 MB) | 260,825 B browser-facing (1,112,109 B raw post-bindgen; pre-bindgen cargo artifact 1,533,163 B / 388,706 B gzipped) | PASS |
| Load→interactive (demo) | — (baseline) | wasm load 52–62 ms; first render 209–301 ms (headless FF 161, Xvfb/swrast) | baseline recorded |
| Extrude (simple) | — (baseline) | native debug 1.01 ms (cadrum) / release harness 1.76 ms (truck) | baseline recorded |
| Boolean (simple) | — (baseline) | native debug 4.63 ms (truck) / 15.18 ms (cadrum); release harness 2.63 ms | baseline recorded |
| Tessellation (box) | — (baseline) | native debug 645.5 µs (truck); 12 triangles at deflection 0.01 | baseline recorded |

### Completion record

- Date: 2026-12-07 · Session handoff: `sessions/SESSION_2026-12-07_PHASE-0.md` · Commit: recorded in the handoff (docs+code commit preceding it)