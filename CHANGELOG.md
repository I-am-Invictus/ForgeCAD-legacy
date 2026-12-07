# CHANGELOG.md

All meaningful changes to ForgeCAD recorded chronologically.
Format loosely follows Keep a Changelog. Newest first.

## [Unreleased]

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