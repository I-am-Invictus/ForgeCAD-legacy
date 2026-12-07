# ForgeCAD

**Rust-first, browser-based parametric CAD.**

ForgeCAD is an Onshape-style, multi-body, parametric CAD application that
runs entirely in the browser. The modeling engine is written in Rust and
compiled to WebAssembly; the interface is TypeScript/React with a Three.js
viewport. Geometry is real B-rep solid modeling from a genuine CAD kernel —
not mesh approximation.

## Status

**Phase 1 (Application Foundation) COMPLETE — next: Phase 2 (Parametric Sketching).**

See [`PROJECT_STATUS.md`](PROJECT_STATUS.md) for the live state.

## Key documents

| Document | Purpose |
|---|---|
| [`AGENTS.md`](AGENTS.md) | Permanent engineering rules — read first, always |
| [`PROJECT_STATUS.md`](PROJECT_STATUS.md) | Current phase, blockers, next actions |
| [`ROADMAP.md`](ROADMAP.md) | Phases 0–8, dependencies, acceptance criteria |
| [`ARCHITECTURE.md`](ARCHITECTURE.md) | Implemented/target architecture |
| [`ENGINEERING_STANDARDS.md`](ENGINEERING_STANDARDS.md) | Code and process standards |
| [`TESTING.md`](TESTING.md) | Testing requirements |
| [`KNOWN_LIMITATIONS.md`](KNOWN_LIMITATIONS.md) | Known gaps and deferred scope |
| [`CHANGELOG.md`](CHANGELOG.md) | Chronological change record |
| [`docs/phases/`](docs/phases/) | Per-phase scope and acceptance criteria |
| [`docs/development/SESSION_PROTOCOL.md`](docs/development/SESSION_PROTOCOL.md) | Session startup protocol + reusable prompt |
| [`sessions/`](sessions/) | Session handoff files |

## Project roadmap (summary)

- **Phase 0** — Technical Foundation (kernel evaluation, Rust→WASM proof)
- **Phase 1** — Application Foundation (documents, Part Studios, viewport, persistence)
- **Phase 2** — Parametric Sketching (constraints, solver, DOF)
- **Phase 3** — Core Feature Modeling (extrude/cut, revolve/cut)
- **Phase 4** — Multi-Body Modeling (booleans, transforms, body management)
- **Phase 5** — Advanced Features (fillet, chamfer, shell, hole, patterns, mirror, draft)
- **Phase 6** — Parametric History (dependency graph, rollback, suppression, undo/redo)
- **Phase 7** — Professional Interface (Onshape-style UI, SolidWorks-style controls)
- **Phase 8** — Engineering and Release (STEP/STL/OBJ, measurements, mass properties, performance)

## For AI agents / new sessions

Start with [`AGENTS.md`](AGENTS.md), then follow
[`docs/development/SESSION_PROTOCOL.md`](docs/development/SESSION_PROTOCOL.md).
The repository — not any conversation — is the source of truth.

## License

TBD (decided no later than Phase 8).