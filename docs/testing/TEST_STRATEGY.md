# TEST_STRATEGY.md — ForgeCAD Testing Strategy

Detailed strategy behind `TESTING.md`. Read alongside the current phase doc.

## 1. Principles

1. **Truth by numbers.** Geometry tests assert analytic quantities
   (volume, area, centroid, inertia, topology counts), never just
   "no error".
2. **Errors are features.** Every operation has a negative test path;
   structured errors are asserted, not just tolerated.
3. **Headless first.** The engine proves itself natively; browser tests
   verify integration, not geometry.
4. **Regressions are permanent.** Every fixed bug gets a test that stays.
5. **Performance is measured, not assumed.** Claims cite benchmarks.

## 2. Layer Detail

### 2.1 Rust unit tests (native)
- Per-crate: kernel facade, document model, features, sketch solver.
- Fast (<1 s per crate target); run on every change.

### 2.2 Integration tests (native)
- Cross-crate workflows: sketch → extrude → boolean → persist → reload.
- Golden corpora live in `tests/` data directories (committed, small).

### 2.3 Geometry correctness corpus
- Growing suite of (operation, expected analytic result) pairs:
  - Primitives: exact V/A/centroid.
  - Extrude/revolve: exact for simple profiles.
  - Booleans: known-intersection volumes (overlapping boxes/cylinders).
  - Phase 5+: volume-band assertions for fillet/chamfer/shell.
- Topology validity checks (closed shells, manifold edges) in debug builds.

### 2.4 Persistence round-trip
- `save → load → semantic equality` for documents at every phase's
  complexity level; negative tests for version/format errors.

### 2.5 WASM smoke tests
- Engine builds for `wasm32-unknown-unknown`; loads in a headless/browser
  context; runs a scripted op sequence (create box, boolean, tessellate)
  and returns expected measurements. Tooling finalized Phase 0/1.

### 2.6 Browser E2E
- Framework decided in Phase 1: **Playwright** on Node 20 + chromium
  headless shell (ADR-0005); suite in `web/e2e/`, run against the
  production build via `vite preview`.
- E2E covers user workflows per phase acceptance criteria (Phase 1 landed
  automated E2E for AC-1.1–1.5/1.8 + performance baselines; extend per
  phase where feasible).

### 2.7 Performance
- `cargo bench` (criterion) native benchmarks per subsystem.
- Browser load/FPS measurements scripted + recorded per phase.
- Budgets and regression policy: `docs/architecture/PERFORMANCE.md`.

### 2.8 Fuzz & soak (Phase 8, infrastructure awareness earlier)
- Fuzz targets: document loader, kernel operation parameters.
- Soak: repeated scripted workflows; monitor WASM heap.

## 3. Test Data Policy

- Golden files small and human-readable where possible.
- No binary blobs >1 MB committed without justification.
- Synthetic generators preferred over captured files for corpora growth.

## 4. CI / Automation Posture

- No CI infrastructure yet (local-first). Phase 8 sets up whatever the
  project needs; until then, phase completion requires recorded local runs
  of: `cargo test --workspace`, clippy, fmt check, WASM build, browser
  verification steps.