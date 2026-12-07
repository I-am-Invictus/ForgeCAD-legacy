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
| ~~KL-001~~ | ~~No Rust toolchain installed~~ | Phase 0 | **Resolved 2026-12-07:** rustc/cargo 1.100.1 + wasm targets; versions in DEVELOPMENT_SETUP.md |
| ~~KL-002~~ | ~~Geometry kernel not yet selected~~ | Phase 0 | **Resolved 2026-12-07:** truck selected via ADR-0003 |
| ~~KL-003~~ | ~~WASM binary size unknown~~ | Phase 0 | **Resolved 2026-12-07:** 260,825 B gzipped browser-facing (budget ≤ 15 MB) |
| KL-004 | Document format version scheme not yet defined | Phase 1 | Must be defined before first persistence implementation |
| KL-005 | truck Booleans reject degenerate placements: coplanar overlapping faces return `None`; coincident/identical solids panic inside truck-topology (`NotSimpleWire`). The adapter converts both to structured `KernelError::OperationFailed` (regression-tested), but the operations do not succeed | Phase 1–4 | Feature code must avoid coplanar/coincident Boolean operands, or surface the error to the user. Revisit at the Phase 5 kernel gate |
| KL-006 | truck feature gaps: no fillet/chamfer/shell/draft; no mass properties (volume/area are tessellation-boundary integrations — exact for planar faces, approximate for curved); edges not shared across faces (box = 24 edges); tessellation has linear deflection only | Phase 5+ | Drives the mandatory kernel re-evaluation gate before Phase 5 (ADR-0003). Feature code must not assume face-shared edges |
| KL-007 | cadrum/OCCT cannot be built to `wasm32-unknown-unknown` on this arm64 host (four verified failure chains in ADR-0003); the OCCT fallback therefore needs an x86 host, atomics-enabled wasi-sdk libc++, or an Emscripten path | Phase 5 gate | If the gate switches to OCCT, solving this is task zero |

## 3. Known Risks

| Risk | Impact | Mitigation |
|---|---|---|
| ~~OCCT-in-WASM size/complexity~~ | ~~Slow loads, large binary~~ | **Resolved 2026-12-07:** OCCT not taken (no WASM path on this host); truck measured at 260,825 B gzipped browser-facing (ADR-0003). OCCT remains the Phase 5 gate fallback |
| Sketch solver robustness (Phase 2) | Under-constrained/contradictory systems | DOF reporting + explicit solver failure states, never silent wrong geometry |
| Kernel edge-case failures (Phase 5+) | Crashes on fillet/chamfer of complex topology | Error propagation rules + regression corpus from day one |

## 4. Unresolved Questions (tracked, not blocking yet)

- Persistence payload format: pure JSON vs. JSON + binary geometry blob
  (Phase 1 decision).
- E2E browser test framework choice (Phase 1 decision, Playwright planned).
  Note: current Node is v18 — Playwright requires Node 20+; a working
  WebDriver (geckodriver 0.37.1 + Firefox 161 + Xvfb) capture path exists and
  is documented in the Phase 0 handoff as the interim option.
- Threading strategy in WASM (Phase 0/1; single-threaded assumed initially).