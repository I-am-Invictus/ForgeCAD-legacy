# PERFORMANCE.md — Performance Budgets & Measurement

> Budgets are targets to measure against, starting Phase 0. They are checked
> at phase completion where applicable (AGENTS.md §9). Reference hardware:
> the development machine; record actual specs in the first measurement
> handoff.

## 1. Budgets (initial, refined as measurements arrive)

| Metric | Budget | Measured from |
|---|---|---|
| WASM engine binary size (Phase 0 spike) | ≤ 15 MB gzipped (stretch: ≤ 8 MB) | Phase 0 |
| Engine load→interactive (dev machine, broadband) | ≤ 3 s | Phase 1 |
| Viewport: 10k-triangle scene | ≥ 30 FPS orbit/pan/zoom | Phase 1+ |
| Single feature recompute (simple solid) | ≤ 100 ms | Phase 3 |
| Boolean op (two moderately complex solids) | ≤ 500 ms | Phase 4 |
| Full document recompute (≤ 50 features) | ≤ 5 s | Phase 6 |
| Save/load round-trip (typical doc) | ≤ 1 s | Phase 1 |
| Sketch solve (≤ 50 entities) live-drag | ≤ 16 ms per frame | Phase 2 |

If a budget is missed, record it in KNOWN_LIMITATIONS.md with measurements
and a plan — do not silently ignore it.

## 2. Measurement Methods

- **Native benchmarks:** `cargo bench` (criterion) for kernel ops, solver,
  recompute. Results recorded in phase docs (not committed binaries).
- **WASM/browser:** scripted load-time + FPS measurements documented in the
  phase handoff; tooling finalized Phase 0/1.
- Every performance claim in docs/handoffs must cite a measurement.

## 3. WASM-Specific Constraints & Strategies

- Binary size is the primary risk (kernel choice dominates). Strategies:
  strip unused kernel modules, prefer static linking control, measure
  gzipped size as the reported metric.
- Memory: `wasm32-unknown-unknown` is 32-bit → ~2–4 GB practical ceiling;
  document memory usage for large scenes; avoid unbounded caches.
- Threading: single-threaded initially (no SharedArrayBuffer/COOP/COEP
  requirements in Phase 0/1). Revisit in Phase 6/8 only if budgets demand;
  such a change requires COOP/COEP hosting notes in DEVELOPMENT_SETUP.md.
- Tessellation deflection defaults: chosen in Phase 0/1 with visual-quality
  checks; render mesh quality is tunable independently of model precision.

## 4. Regression Policy

- Performance regressions >20% on benchmarked ops block phase completion
  (noted in the phase doc) unless justified and recorded.
- Benchmark corpora grow each phase with realistic (not worst-case-only)
  models.