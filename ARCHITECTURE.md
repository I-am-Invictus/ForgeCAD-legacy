# ARCHITECTURE.md — ForgeCAD Architecture

> Describes the **implemented** architecture. As of bootstrap no application
> code exists; sections marked *(target)* describe the agreed design intent
> that Phases 0–1 must validate and implement. Update this file whenever the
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

## 2. Planned Rust Workspace *(target, finalized in Phases 0–1)*

| Crate | Responsibility | State |
|---|---|---|
| `forge-kernel` | Abstraction facade over the geometry kernel: `GeometryKernel` trait, `KernelError`, `Mesh`, `SolidHandle`. Dependency-free. | Implemented (Phase 0) |
| `forge-kernel-truck` | truck adapter (ADR-0003): solid creation, extrude, Booleans, tessellation; tessellation-derived volume/area; panic-catching Boolean boundary. | Implemented (Phase 0) |
| `forge-demo` | Native demo harness + analytic acceptance tests (headless, no DOM). | Implemented (Phase 0) |
| `forge-wasm` | wasm-bindgen bridge: `WasmKernel`, `TriMesh` JS-facing API, mesh export. | Implemented (Phase 0, minimal) |
| `forge-doc` | Document model: Document, PartStudio, Body, Feature; versioned serialization. | Phase 1 |
| `forge-features` | Feature definitions and evaluation (extrude, cut, revolve, …), ordered history execution, dependency graph (Phase 6). | Later |
| `forge-sketch` | 2D sketch geometry, constraint system, solver, DOF analysis. | Phase 2 |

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

## 6. Persistence

- Document serialized to a **versioned** format (JSON envelope + geometry
  payload strategy decided in Phase 1).
- Every save bumps/validates `format_version`; loaders refuse or migrate
  unknown/newer versions with explicit errors (never silent corruption).
- Round-trip tests (save → load → compare) are mandatory from Phase 1 on.

## 7. Current Implementation State

| Component | State |
|---|---|
| Documentation foundation | Implemented (bootstrap) |
| Rust workspace | 5 crates: forge-kernel, forge-kernel-truck, forge-demo, forge-wasm (Phase 0); forge-doc/forge-features/forge-sketch pending |
| Web application | `web/index.html` demo page (Three.js r187 vendored); product UI is Phase 1+ |
| Geometry kernel | **truck** via `forge-kernel-truck` (ADR-0003); OCCT/cadrum is the Phase 5 gate fallback |
| WASM bridge | `forge-wasm` + wasm-bindgen 0.2.130; browser-facing engine 260,825 B gzipped |
| Headless browser verification | geckodriver + Firefox 161 + Xvfb (procedure in Phase 0 handoff / DEVELOPMENT_SETUP §5) |