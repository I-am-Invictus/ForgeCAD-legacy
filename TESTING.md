# TESTING.md — ForgeCAD Testing Requirements

How testing works in ForgeCAD and what each phase must deliver. Detailed
strategy: `docs/testing/TEST_STRATEGY.md`.

---

## 1. Test Layers

| Layer | Runs on | Purpose |
|---|---|---|
| Rust unit tests | native | Crates, solvers, document logic, feature evaluation |
| Rust integration tests | native | Cross-crate workflows (sketch → feature → body) |
| Golden/analytic geometry tests | native | Verify kernel results against exact known values |
| WASM smoke tests | browser (scripted) | Engine loads and executes in the real target |
| Browser E2E tests | browser | UI workflows (framework chosen Phase 1; Playwright planned) |
| Performance benchmarks | native + browser | Budgets in `docs/architecture/PERFORMANCE.md` |

## 2. Hard Rules

- **Failing tests block phase completion** (AGENTS.md §4/§9). No exceptions
  without an explicit, documented blocker in the handoff.
- Geometry tests must assert **real numeric results** (volume, area,
  centroid, topology counts) against analytically known values — never
  "it didn't crash".
- Every bug fix ships with a regression test.
- Persistence round-trip tests (save → load → semantic equality) are
  mandatory from Phase 1 onward.

## 3. Commands

Exact commands are finalized in Phase 0/1 and recorded here. Planned shape:

```text
cargo test --workspace            # all Rust unit + integration tests
cargo clippy --workspace -- -D warnings
cargo fmt --check
# WASM build + browser smoke: scripts finalized in Phase 0/1
```

## 4. Per-Phase Testing Obligations (summary)

| Phase | Minimum required testing |
|---|---|
| 0 | Kernel spike tests (native) + WASM smoke demo + recorded benchmarks |
| 1 | Document model unit tests, persistence round-trip integration tests, viewport smoke |
| 2 | Solver unit + golden tests (DOF, constraint satisfaction), sketch UI E2E |
| 3 | Feature evaluation tests for all 4 features × 4 op types, analytic volume checks |
| 4 | Boolean correctness suite (analytic volumes), transform tests |
| 5 | Per-feature correctness tests incl. failure cases (impossible fillets, etc.) |
| 6 | History recompute tests, rollback/suppression invariants, undo/redo property tests |
| 7 | E2E interaction tests for core workflows |
| 8 | Export/import round-trips, measurement validation, fuzz + soak, perf budgets |

Full detail per phase lives in `docs/phases/PHASE_N.md`.