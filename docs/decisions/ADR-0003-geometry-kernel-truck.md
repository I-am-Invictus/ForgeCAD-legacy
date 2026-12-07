# ADR-0003 — Geometry Kernel: truck for Phases 0–4, Mandatory Re-evaluation Gate Before Phase 5

- **Status:** Accepted
- **Date:** 2026-12-07
- **Deciders:** Phase 0 session (supersedes the deferral in ADR-0002)

## Context

AGENTS.md §3.3 mandates a genuine CAD geometry kernel (B-rep topology, exact
surfaces, real Boolean operations). ADR-0002 deferred the choice to Phase 0
with measured evidence. Phase 0 evaluated the two viable Rust candidates on
the development machine (aarch64 Linux, Firefox 161 headless under Xvfb for
browser runs):

1. **truck family** (`truck-modeling` 0.6.0, `truck-shapeops` 0.4.0,
   `truck-topology` 0.6.0, `truck-polymesh` 0.6.0) — a pure-Rust B-rep
   kernel: exact planes/curves/surfaces, sweep-based solid creation
   (tsweep/rsweep), Boolean `and`/`or`/`not`, linear-deflection tessellation.
   License: Apache-2.0.
2. **cadrum 0.9.3** — Rust bindings over OpenCascade (OCCT): the full OCCT
   feature set (fillets/chamfers, shells, mass properties, STEP I/O).
   License: LGPL-2.1 obligations inherited from OCCT.

### Measurements (development machine, debug builds unless noted)

| Metric | truck | cadrum (OCCT) |
|---|---|---|
| Box creation ×2 | 1.149259 ms | 249.852 µs |
| Extrude (rect profile → solid) | (sweep; release harness 1.764648 ms) | 1.009952 ms |
| Boolean (transversal boxes) | 4.628723 ms | 15.180133 ms |
| Tessellation (box, deflection 0.01) | 645.537 µs | 1.100917 ms |
| Analytic correctness (V/A, booleans 1875/875/125) | PASS | PASS |
| `wasm32-unknown-unknown` release build | **OK: 1,533,163 B cargo artifact; browser-facing post-bindgen 1,112,109 B raw / 260,825 B gzipped** | **FAILS on this host** (chains below) |
| Browser run (headless FF 161) | loads in 52–62 ms; first render 209–301 ms; all five volumes correct in-browser | not runnable |
| License | Apache-2.0 | LGPL-2.1 (via OCCT) |

**cadrum WASM failure chains (all verified, logs in the Phase 0 handoff):**

1. `ghcr.io/lzpel/cross-wasm32-unknown-unknown` toolchain image: no
   `linux/arm64/v8` manifest on this host's architecture.
2. Docker amd64 emulation via qemu: `rustc -vV` dies with SIGSEGV
   (`qemu: uncaught target signal 11`).
3. wasi-sdk 24 + `wasm32-wasip1-threads`: linker rejects
   `R_WASM_MEMORY_ADDR_TLS_SLEB` relocation against `errno` in a non-TLS
   section.
4. wasi-sdk 34 + `wasm32-wasip1-threads`: same TLS/`errno` relocation, plus
   `--shared-memory is disallowed by errno.c.obj because it was not compiled
   with 'atomics' or 'bulk-memory' features`.

Plain `wasm32-wasip1` fails earlier (`<shared_mutex>` unsupported without
libc++ threads); `wasm32-unknown-unknown` fails on `<wasi/version.h>`.

### Capability gaps observed

- **truck:** no mass-properties API (volume/area must be integrated over the
  tessellated boundary); no fillet/chamfer/shell; edges are not shared across
  faces (a box reports 24 edges, not 12); Boolean robustness limits measured
  below; tessellation is linear deflection only (no angular control).
- **truck Boolean degeneracy (root-caused in Phase 0):** with coplanar
  overlapping faces, `or` returns `None` at every tolerance tested (1e-4 …
  0.1); with coincident/identical solids the kernel panics inside
  truck-topology (`RemoveTry::remove_try`, `Error::NotSimpleWire`,
  "This wire is not simple"). Non-degenerate transversal placements succeed
  at tolerance 1e-4. The adapter therefore catches kernel panics at the WASM
  boundary and converts them to structured `KernelError::OperationFailed`
  (regression tests: `coplanar_union_is_structured_error`,
  `coincident_union_panic_is_structured_error`).
- **cadrum:** full OCCT feature set, but unusable in the browser on this
  host and carries LGPL-2.1 obligations.

## Decision

1. **Adopt the truck family as the geometry kernel for Phase 0 and Phases
   1–4**, behind the existing `forge-kernel` facade with the truck-specific
   code isolated in `crates/forge-kernel-truck`.
2. **Measurement policy:** because truck exposes no mass properties, volume
   and area are computed by integrating over the tessellated boundary
   (divergence theorem for volume, triangle-area sum for area). This is exact
   for planar-faced solids and is validated against analytic expectations in
   automated tests (`box_analytic`, `extrude_analytic`, `booleans_analytic`).
3. **Boolean semantics:** truck-shapeops exports only `and` and `or`;
   difference is implemented as `and(a, not(b))` with
   `BOOLEAN_TOLERANCE = 1e-4`. Degenerate placements (coplanar/coincident
   faces) are documented as unsupported; kernel panics are caught at the
   adapter boundary and surface as structured errors, never as crashes or
   silent wrong geometry.
4. **Topology semantics:** downstream features must not assume edges are
   shared between faces (box = 24 edges). Recorded in KNOWN_LIMITATIONS.
5. **Mandatory kernel re-evaluation gate before Phase 5** (Advanced
   Features: fillets, chamfers, shells, drafts). truck lacks these; if Phase
   4 models cannot be extended to Phase 5 scope with truck, the fallback is
   **cadrum/OCCT behind a second adapter crate**, which first requires a
   working OCCT→WASM toolchain (x86 host, or wasi-sdk with atomics-enabled
   libc++, or an Emscripten path). The gate outcome is recorded as a new ADR.
6. The measured WASM footprint (260,825 B gzipped browser-facing; 1,112,109 B
   raw post-bindgen) satisfies the Phase 0 budget (≤ 15 MB, stretch ≤ 8 MB)
   with large margin.

## Consequences

- Positive: a real B-rep kernel runs end-to-end in the browser today at
  ~0.37 MB gzipped; Apache-2.0 keeps distribution unencumbered; the facade
  keeps the kernel swappable.
- Negative: fillet/chamfer/shell are unavailable until the Phase 5 gate;
  Boolean robustness against degenerate placements is limited (structured
  errors, not results); volume/area are tessellation-derived (exact for
  planar solids, approximate for curved ones — to be revisited with the
  gate); edge-manifold assumptions are forbidden in feature code.
- The cadrum/OCCT fallback remains documented but unproven in-browser; the
  toolchain blockers are recorded so a future session does not rediscover
  them.

## Alternatives Considered

- **cadrum/OCCT now:** rejected — no working `wasm32-unknown-unknown` path on
  this host (four verified failure chains), LGPL-2.1 obligations, and 3–4×
  slower debug-mode booleans in native probes. Retained as the Phase 5 gate
  fallback.
- **Custom/partial kernel:** rejected — enormous effort and correctness risk
  (ADR-0002 already rejected this for now).
- **Mesh-only modeling:** rejected — violates AGENTS.md §3.3/§3.4.