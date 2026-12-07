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

| Crate | Responsibility |
|---|---|
| `forge-kernel` | Abstraction facade over the chosen geometry kernel (Phase 0 decision, ADR). Solid, curve/surface, Boolean, tessellation APIs. Kernel-specific code isolated here. |
| `forge-doc` | Document model: Document, PartStudio, Body, Feature; versioned serialization. |
| `forge-features` | Feature definitions and evaluation (extrude, cut, revolve, …), ordered history execution, dependency graph (Phase 6). |
| `forge-sketch` | 2D sketch geometry, constraint system, solver, DOF analysis. |
| `forge-wasm` | wasm-bindgen bridge: JS-facing API, command dispatch, mesh export. |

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

Phase 0 evaluates candidates (OCCT via Rust bindings is the leading option;
lighter custom/partial kernels are alternatives) and records the decision as
an ADR with measurements. `forge-kernel` exposes a stable facade so the rest
of the engine never depends on kernel-specific types. Details:
`docs/architecture/GEOMETRY_KERNEL.md`.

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
| Rust workspace | Not created (Phase 0/1) |
| Web application | Not created (Phase 0/1) |
| Geometry kernel | Not selected (Phase 0 decision) |