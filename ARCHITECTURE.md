# ARCHITECTURE.md — ForgeCAD Architecture

> Describes the **implemented** architecture (current as of Phase 1
> completion, 2026-12-07). Sections marked *(target)* describe agreed
> design intent not yet implemented. Update this file whenever the
> implemented architecture changes.

---

## 1. System Overview

```text
┌────────────────────────────────────────────────────────────┐
│  Browser                                                    │
│  ┌──────────────────────────────────────────────────────┐  │
│  │  TypeScript / React UI (thin presentation layer)     │  │
│  │  viewport (Three.js) · feature tree · panels · input │  │
│  └───────────────▲──────────────────────┬───────────────┘  │
│                  │ render meshes        │ commands (JSON)   │
│  ┌───────────────┴──────────────────────▼───────────────┐  │
│  │  Rust/WASM engine  (crates/, wasm-bindgen boundary)  │  │
│  │  document model · feature engine · sketch solver     │  │
│  │  geometry kernel (B-rep, booleans, tessellation)     │  │
│  └──────────────────────────────────────────────────────┘  │
└────────────────────────────────────────────────────────────┘
```

Boundaries (non-negotiable):

- The Rust crates compile and test **headlessly** (native target) with zero
  DOM/WebGL dependency. Browser integration happens only at the WASM bridge.
- Three.js receives tessellated meshes produced by the kernel; it never
  computes geometry.
- The UI sends commands and receives state; it holds no model truth.

## 2. Rust Workspace *(finalized in Phases 0–1)*

| Crate | Responsibility | State |
|---|---|---|
| `forge-kernel` | Abstraction facade over the geometry kernel: `GeometryKernel` trait, `KernelError`, `Mesh`, `SolidHandle`. Dependency-free. | Implemented (Phase 0) |
| `forge-kernel-truck` | truck adapter (ADR-0003): solid creation, extrude, Booleans, tessellation; tessellation-derived volume/area; panic-catching Boolean boundary. | Implemented (Phase 0) |
| `forge-demo` | Native demo harness + analytic acceptance tests (headless, no DOM). | Implemented (Phase 0) |
| `forge-wasm` | wasm-bindgen bridge: `WasmKernel`, `TriMesh` JS-facing API, mesh export. | Implemented (Phase 0, minimal) |
| `forge-doc` | Document model: Document, PartStudio, Body, Feature; versioned serialization (ADR-0004). | Implemented (Phase 1) |
| `forge-features` | Feature definitions and evaluation (extrude, cut, revolve, …), ordered history execution, dependency graph (Phase 6). Seed-feature evaluation (box/cylinder) implemented in Phase 1. | Partial (Phase 1 seed evaluation; feature set Phase 3+) |
| `forge-sketch` | 2D sketch geometry, constraint system (19 kinds), in-house Levenberg–Marquardt solver, rank-based DOF analysis (ADR-0006). | Implemented (Phase 2, Rust side) |

Naming may adjust in Phase 0/1; responsibilities may not move across the
kernel/UI boundary without an ADR.

## 3. Domain Model

- **Document** — persistence root. Contains named Part Studios. Versioned
  format with explicit migration policy.
- **Part Studio** — independent modeling environment; contains multiple
  **solid bodies** and exactly **one shared ordered feature history**.
- **Body** — an independent solid. Bodies do not implicitly reference each
  other; relationships are created only by features (booleans, ops targeting).
- **Feature** — an ordered, parameterized operation in a Part Studio's
  history (primitive, extrude, cut, …). Features reference sketches and
  bodies by stable IDs.
- **Sketch** — a 2D parametric profile (entities + constraints) solved by
  `forge-sketch` (ADR-0006). A `FeatureKind::Sketch` holds the solved
  geometry and produces **no solid**; later 3D features (Phase 3+) will
  reference sketches by ID to build bodies.

Details: `docs/architecture/DOCUMENT_MODEL.md`, `FEATURE_ENGINE.md`.

## 4. Geometry Kernel Strategy

Phase 0 evaluated the candidates and selected **truck** (ADR-0003); cadrum/
OCCT is the designated fallback behind a mandatory re-evaluation gate before
Phase 5. `forge-kernel` exposes a stable facade so the rest of the engine
never depends on kernel-specific types; truck-specific code lives in
`forge-kernel-truck`. Details: `docs/architecture/GEOMETRY_KERNEL.md`,
`docs/decisions/ADR-0003-geometry-kernel-truck.md`.

## 5. Rendering Pipeline

1. Feature evaluation produces/updates B-rep solids in the engine.
2. Kernel tessellation produces triangle meshes (tolerance-controlled).
3. Meshes cross the WASM boundary (typed arrays / zero-copy where viable).
4. Three.js renders with edge extraction for CAD-style display.

Details: `docs/architecture/PERFORMANCE.md` (budgets), Phase 0 demo proves
the pipeline.

## 6. Persistence (implemented in Phase 1, ADR-0004)

- Document serialized to a **versioned** UTF-8 JSON envelope
  (`format_version`, `app_version`, `kernel.name`, `document` tree);
  `.fcad` extension. Geometry is **derived state**: never stored,
  reconstructed by re-evaluating the feature history through the kernel.
- Every save validates `format_version`; loaders refuse newer versions
  (`version_too_new`), apply the registered migration chain for older
  versions (`version_unsupported` if none), and reject malformed trees —
  explicit structured errors, never silent corruption or partial loads.
- Round-trip tests (save → load → compare) are in place
  (`crates/forge-doc/tests/persistence.rs`, E2E AC-1.4) and remain
  mandatory from Phase 1 on.

## 7. Current Implementation State (as of Phase 2 in progress, 2026-12-07)

| Component | State |
|---|---|
| Documentation foundation | Implemented (bootstrap) |
| Rust workspace | 7 crates: forge-kernel, forge-kernel-truck, forge-demo, forge-wasm (Phase 0); forge-doc, forge-features (Phase 1, seed evaluation); **forge-sketch (Phase 2 — engine + document integration complete, Rust side; WASM API + sketch UI pending)** |
| Web application | React 19 + TypeScript strict + Vite 6 + Three.js 0.187 product app (`web/src/`): document/studio/parts/feature-tree UI, viewport with orbit/pan/zoom + selection + edges, FS Access API save/load (Phase 1); Phase 0 demo preserved at `web/phase0/` |
| Geometry kernel | **truck** via `forge-kernel-truck` (ADR-0003); OCCT/cadrum is the Phase 5 gate fallback |
| WASM bridge | `forge-wasm` `Engine` API + wasm-bindgen 0.2.130; browser-facing engine 478,953 B gzipped |
| E2E testing | Playwright + chromium headless shell on Node 20.18.1 (`web/e2e/`, ADR-0005); 7 acceptance tests |
| Headless browser verification | Playwright primary (ADR-0005); geckodriver + Firefox 161 + Xvfb documented as fallback (Phase 0 handoff §2.5 / DEVELOPMENT_SETUP §5) |