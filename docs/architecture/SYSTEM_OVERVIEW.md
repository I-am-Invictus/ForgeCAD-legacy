# SYSTEM_OVERVIEW.md — ForgeCAD System Overview

> Target architecture as agreed at bootstrap. Phases 0–1 validate and
> implement it; update this file when reality diverges.

## 1. Purpose

ForgeCAD is a browser-based parametric solid CAD system:

- **Rust** implements everything computational (kernel bridge, documents,
  features, sketch solving) and compiles to **WebAssembly**.
- **TypeScript/React** implements the interface; **Three.js** renders
  tessellated B-rep meshes produced by the kernel.
- Workflow model: **documents** containing multiple **Part Studios**; each
  Part Studio contains multiple independent **solid bodies** driven by one
  shared ordered **feature history**.

## 2. Runtime Topology

Single-threaded (initial) execution model:

```text
User input (React)
   → command objects (serialized, versioned)
   → wasm-bindgen boundary
   → engine: document model → feature engine → kernel ops
   → state + tessellated meshes returned to JS
   → React re-render + Three.js scene update
```

The engine is synchronous per command in early phases; async/worker
strategies are a Phase 6+/8 optimization decision, not a bootstrap concern.

## 3. Component Map

| Component | Home | Doc |
|---|---|---|
| Kernel facade + kernel adapter | `crates/forge-kernel` | `GEOMETRY_KERNEL.md` |
| Document model + persistence | `crates/forge-doc` | `DOCUMENT_MODEL.md` |
| Feature definitions/evaluation/history | `crates/forge-features` | `FEATURE_ENGINE.md` |
| Sketch geometry + constraints + solver | `crates/forge-sketch` | `SKETCH_SOLVER.md` |
| WASM bridge | `crates/forge-wasm` | this file §4 |
| UI shell, viewport, panels | `web/` | Phase 7 spec for UX detail |

Crate names are provisional (Phase 0/1 may rename); the **boundaries** are
fixed by AGENTS.md §3.

## 4. WASM Boundary Contract (principles)

- JS never calls kernel types directly; it calls a small command API.
- All cross-boundary data is plain (numbers, strings, typed arrays, JSON).
- Errors cross as structured error objects with machine-readable codes.
- Meshes cross as flat typed arrays (positions/normals/indices) with a
  documented layout.

## 5. Headless Guarantee

Every Rust crate builds and tests on the native target with no DOM, WebGL,
or browser assumptions. CI-style verification = `cargo test --workspace`
passing natively, plus WASM build + browser smoke tests.

## 6. Failure Handling Philosophy

Geometry failures are first-class: kernel errors propagate to the feature
engine, which marks the feature errored in the history (surfaced in UI from
Phase 3+), and records the error in tests/handoffs during development.
No fallback geometry, no silent success.