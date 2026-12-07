# ADR-0002 — Geometry Kernel Selection Deferred to Phase 0 Evaluation

- **Status:** Accepted
- **Date:** 2026-12-07
- **Deciders:** project bootstrap session

## Context

AGENTS.md §3.3 mandates a genuine CAD geometry kernel (B-rep, exact surfaces,
real booleans). The leading candidate family is OpenCascade (OCCT) exposed to
Rust via bindings, but WASM binary size, binding maturity, and licensing
risk are unverified on this project's target. Choosing a kernel before
measuring it risks locking in an unusable WASM footprint; choosing no kernel
risks building product features on a fake foundation.

## Decision

1. Kernel selection is **deferred to Phase 0**, which must evaluate
   candidates against the requirements in `docs/architecture/GEOMETRY_KERNEL.md`
   §1 with measured data (WASM size, load time, op timings, feature
   coverage, license).
2. The outcome is recorded as **ADR-0003** (created in Phase 0).
3. Until ADR-0003 exists, no product feature work that depends on kernel
   semantics may begin (Phase 1 is blocked on Phase 0 by design).
4. All engine code talks to a kernel facade (`forge-kernel`) so the chosen
   kernel stays isolated behind an adapter.

## Consequences

- Positive: the decision is evidence-based; the rest of the architecture is
  kernel-agnostic regardless of outcome.
- Negative: Phase 0 is a gate — no application features until it passes.
  This is intentional and matches the roadmap.

## Alternatives Considered

- Pick OCCT now to save time — rejected: unmeasured WASM size/complexity is
  the single largest technical risk to the whole project.
- Build a custom kernel — rejected for now: enormous effort, high correctness
  risk; may be revisited only if Phase 0 candidates all fail requirements.
- Mesh-based modeling — rejected: violates AGENTS.md §3.3/§3.4 (not a real
  CAD kernel).