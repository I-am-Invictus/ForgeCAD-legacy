# CHANGELOG.md

All meaningful changes to ForgeCAD recorded chronologically.
Format loosely follows Keep a Changelog. Newest first.

## [Unreleased]

### 2026-12-07 — Phase 2: Parametric Sketching (IN PROGRESS — Rust side complete)

Commit: *(uncommitted — work in progress on top of `401a7c3`)*. The Rust
side of Phase 2 is complete and green (116 workspace tests, fmt/clippy
clean); the WASM API, sketch UI, E2E, performance measurement, and phase
docs remain. Evidence: `sessions/SESSION_2026-12-07_PHASE-2.md`.

**Added**
- `crates/forge-sketch` — the 2D sketch engine (new workspace crate):
  entities (Point, Line, Circle, Arc + construction flag), 19 constraint
  kinds (12 geometric + 7 dimensional), an in-house Levenberg–Marquardt
  solver with rank-based DOF/redundancy reporting and conflict-only
  `OverConstrained` semantics (ADR-0006), `SketchPlane` (Top/Front/Right),
  structural validation, and serde persistence. 57 tests (26 unit + 20
  golden + 4 property + 7 serialization).
- `forge-doc`: `FeatureKind::Sketch(Sketch)` (additive; `Copy` dropped from
  the `FeatureKind` derive), `Document::add_sketch_feature`, the body-output
  invariant relaxed for sketches, and structural validation on feature add.
  +6 tests (document model + persistence round-trip).
- `forge-features`: sketch features evaluate to **no solid** (never
  fabricated). +2 tests.
- ADR-0006 (sketch solver approach), indexed.

**Fixed (discovered during Phase 2)**
- `Solver::resolve` evaluated point references against the *stored* entity
  kind instead of the current parameters, so finite differences vanished and
  the Jacobian was all zeros (wrong rank/DOF). Now reconstructs the current
  kind from parameters before resolving.
- The max-residual fold compared `|acc|` against the *signed* residual,
  dropping negative residuals so `max_residual` stayed 0 and the solver
  "converged" instantly on unsolved systems. Now folds on `|residual|`.

**Known limitations added**
- KL-008: documents containing sketch features cannot be read by pre-Phase-2
  builds (forward incompatibility); `format_version` stays 1.

### 2026-12-07 — Phase 1: Application Foundation COMPLETE

Commit: `d078d42c2f3a40083a535a96de3d61f89892ca74`. All 8 acceptance
criteria PASS (evidence: `sessions/SESSION_2026-12-07_PHASE-1.md` §4).
Note: the Phase 1 session committed code without a handoff or doc updates;
the handoff and this reconciliation were authored by a later same-day
session and distinguish re-verified results from session-reported ones.

**Added**
- `crates/forge-doc` — document model (Document → PartStudio → Body +
  one ordered Feature history per Studio; UUID-style IDs; `validate()`
  invariants: ownership, orphan bodies, dangling references) and versioned
  persistence per ADR-0004: JSON envelope (`format_version`, `app_version`,
  `kernel.name`), `.fcad` extension, geometry derived from feature history,
  migration registry, structured errors (`version_too_new`,
  `version_unsupported`, `malformed`, `invalid_document`).
- `crates/forge-features` — seed feature evaluation: `evaluate()` maps
  every body to a kernel solid by re-evaluating the ordered history
  (box/cylinder), `FeatureError` with feature context.
- `crates/forge-kernel-truck` — cylinder primitive (analytic volume test),
  positioned boxes, `translate`, deduplicated edge extraction for
  CAD-style rendering.
- `crates/forge-wasm` — `Engine` JS API: new/open/save document, Part
  Studio CRUD, box/cylinder features, body delete, `body_mesh`,
  `body_edges`, `body_volume`; structured errors as plain JS objects
  `{kind, context, message}`.
- `web/` application — React 19 + TypeScript strict + Vite 6 + Three.js
  0.187: document new/open/save, Part Studio list, parts list, feature
  tree, error banner; viewport with SolidWorks-like controls (middle =
  orbit, Shift+middle = pan, Ctrl+middle = zoom, wheel = zoom), selection
  highlight, edge rendering; File System Access API persistence with
  download/upload fallback; `window.__forge` test hooks. Phase 0 demo
  preserved at `web/phase0/`.
- E2E suite `web/e2e/app.spec.ts` (7 tests: AC-1.1–1.5, AC-1.8, AC-1.7
  baselines) on Playwright + chromium headless shell, run against the
  production build via `vite preview` (ADR-0005; Node 20.18.1 at
  `~/.local/node20`, system Node 18 untouched).
- ADR-0004 (persistence format) and ADR-0005 (E2E framework), indexed.

**Fixed (discovered during Phase 1)**
- Viewport control binding order: modifier-specific bindings must precede
  the bare-button fallback, or Shift/Ctrl+middle drags are swallowed by
  plain orbit (`web/src/viewport/controls.ts`).
- `serde_wasm_bindgen` structured errors must serialize with
  `Serializer::json_compatible()` so they cross as plain JS objects, not
  ES Maps (`crates/forge-wasm/src/lib.rs`).
- Playwright mutations require a React commit/settle step (three rAF
  frames) before dependent commands; all mutations now route through the
  `fx` wrappers (`web/e2e/app.spec.ts`).

**Measured (re-verified at the Phase 1 commit; SwiftShader software
rendering unless noted)**
- `cargo test --workspace`: 51 passed, 0 failed; fmt/clippy clean.
- WASM: 1,430,099 B raw / 478,953 B gzipped (≤ 15 MB budget).
- Baselines: startup 158.7 ms + first render 24.3 ms (≤ 3 s); save/load
  round-trip 7 ms (≤ 1 s); orbit FPS on a 14,304-triangle scene 52.66
  re-verified / 41.7 reported by the Phase 1 session (≥ 30 budget).

**Changed**
- `scripts/build-wasm.sh` emits bindings to `web/public/pkg`;
  `.gitignore` extended for Node/Vite/Playwright artifacts.
- KNOWN_LIMITATIONS: KL-004 resolved (format version scheme defined,
  ADR-0004); persistence-format and E2E-framework open questions closed.

### 2026-12-07 — Phase 0: Technical Foundation COMPLETE

**Added**
- Rust workspace (`crates/`): `forge-kernel` (dependency-free facade:
  `GeometryKernel`, `KernelError`, `Mesh`, `SolidHandle`),
  `forge-kernel-truck` (truck adapter incl. tessellation-derived volume/area
  and panic-catching Boolean boundary), `forge-demo` (native demo harness +
  analytic acceptance tests), `forge-wasm` (wasm-bindgen bridge).
- `web/` browser demo: `index.html` (Three.js r187 vendored in `web/vendor/`,
  self-verifying status overlay, error-propagation demo), `pkg/` (generated
  wasm-bindgen bindings), `ready.txt` (load-event sync for headless capture).
- `docs/decisions/ADR-0003-geometry-kernel-truck.md` — kernel decision with
  measured data; truck for Phases 0–4; mandatory re-evaluation gate before
  Phase 5; cadrum/OCCT fallback.
- `docs/phases/phase0-demo-render.png` — headless browser evidence screenshot.
- `scripts/build-wasm.sh` — repeatable WASM build + bindings generation.

**Dependencies introduced**
- `truck-modeling` 0.6.0, `truck-shapeops` 0.4.0 (+ transitive truck-* crates)
  via `forge-kernel-truck`.
- `wasm-bindgen` 0.2.130 (crate + matching CLI) via `forge-wasm`.
- Three.js 0.187.0 vendored as static files in `web/vendor/` (MIT).

**Decisions**
- Kernel: truck behind `forge-kernel` facade (ADR-0003).
- Volume/area measured by tessellation-boundary integration (truck has no
  mass properties); exact for planar solids, validated analytically.
- Boolean difference = `and(a, not(b))` at tolerance 1e-4; degenerate
  coplanar/coincident placements return structured errors (kernel panic
  caught at the adapter boundary).

**Changed / resolved**
- KNOWN_LIMITATIONS: KL-001 (toolchain), KL-002 (kernel), KL-003 (WASM size)
  resolved; new KL-005…KL-007 added (truck Boolean degeneracy, truck feature
  gaps, cadrum WASM blockers).
- DEVELOPMENT_SETUP: toolchain versions, commands, and browser-verification
  procedure recorded.

### 2026-12-07 — Bootstrap: project governance & documentation foundation

**Added**
- `AGENTS.md` — permanent engineering instructions (project identity,
  architectural principles, mandatory rules, phase/session discipline,
  context-management policy).
- `README.md`, `ROADMAP.md` (Phases 0–8 with dependencies),
  `PROJECT_STATUS.md`, `ARCHITECTURE.md` (target architecture),
  `ENGINEERING_STANDARDS.md`, `TESTING.md`, `KNOWN_LIMITATIONS.md`.
- `docs/architecture/` — SYSTEM_OVERVIEW, GEOMETRY_KERNEL, DOCUMENT_MODEL,
  FEATURE_ENGINE, SKETCH_SOLVER, PERFORMANCE.
- `docs/decisions/` — ADR index + ADR-0001 (documentation-governed
  multi-session workflow), ADR-0002 (geometry kernel selection deferred to
  Phase 0 evaluation).
- `docs/phases/PHASE_0.md` … `PHASE_8.md` — per-phase scope, tasks,
  acceptance criteria.
- `docs/development/SESSION_PROTOCOL.md` — session startup protocol,
  phase-completion protocol, reusable phase-start prompt.
- `docs/development/DEVELOPMENT_SETUP.md`, `docs/testing/TEST_STRATEGY.md`,
  `docs/handoffs/README.md`, `sessions/README.md`, `scripts/README.md`.
- Bootstrap session handoff `sessions/SESSION_2026-12-07_PHASE-0-PRE.md`.

**Decisions**
- Assemblies explicitly out of scope (AGENTS.md §3.8).
- One phase per session, strict phase ordering, PASS/FAIL/NOT TESTED
  acceptance evaluation.

**Changed**
- Nothing — no application code exists yet.

### Environment notes recorded at bootstrap
- Git repo initialized (branch `main`, remote `origin`).
- Node v18.19.1 present; Rust toolchain absent (Phase 0 task, KL-001).