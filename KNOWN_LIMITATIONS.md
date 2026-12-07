# KNOWN_LIMITATIONS.md — ForgeCAD Known Limitations & Deferred Scope

Updated every session. Items here are **deliberate** gaps or risks, not
oversights. Remove an item only when it is genuinely resolved, with a CHANGELOG
entry.

---

## 1. Deliberately Out of Scope (initial roadmap)

| Item | Rationale |
|---|---|
| **Assemblies** (multi-document mating/constraints) | Explicitly excluded by AGENTS.md §3.8. Multi-body Part Studios cover single-document multi-body needs. Revisit only via a roadmap change + ADR. |
| Real-time collaboration / cloud sync | Not in roadmap. Documents are local files. |
| Sheet metal, weldments, drawings/2D documentation output | Not in roadmap Phases 0–8. |
| Surface modeling (non-solid B-rep workflows) | Kernel may support it; product scope is solid modeling. |
| Native desktop/mobile packaging | Browser-only target. |

## 2. Current Technical Limitations

| ID | Limitation | Affected phase | Notes |
|---|---|---|---|
| KL-001 | No Rust toolchain installed on the development machine yet | Phase 0 | Install via rustup; record versions in DEVELOPMENT_SETUP.md |
| KL-002 | Geometry kernel not yet selected | Phase 0 | Decision gated on Phase 0 evaluation + ADR |
| KL-003 | WASM binary size of the chosen kernel unknown until Phase 0 measurements | Phase 0 | May force kernel/config trade-offs |
| KL-004 | Document format version scheme not yet defined | Phase 1 | Must be defined before first persistence implementation |

## 3. Known Risks

| Risk | Impact | Mitigation |
|---|---|---|
| OCCT-in-WASM size/complexity | Slow loads, large binary | Phase 0 measures before committing; fallback candidates evaluated in same spike |
| Sketch solver robustness (Phase 2) | Under-constrained/contradictory systems | DOF reporting + explicit solver failure states, never silent wrong geometry |
| Kernel edge-case failures (Phase 5+) | Crashes on fillet/chamfer of complex topology | Error propagation rules + regression corpus from day one |

## 4. Unresolved Questions (tracked, not blocking yet)

- Persistence payload format: pure JSON vs. JSON + binary geometry blob
  (Phase 1 decision).
- E2E browser test framework choice (Phase 1 decision, Playwright planned).
- Threading strategy in WASM (Phase 0/1; single-threaded assumed initially).