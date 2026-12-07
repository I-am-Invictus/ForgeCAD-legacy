# PHASE_6.md — Parametric History

- **Status:** NOT STARTED
- **Dependencies:** Phase 5 COMPLETE

## 1. Objective

A real history-based modeler: explicit dependency graph, feature editing with
correct downstream recompute, rollback, suppression, and undo/redo across
all editing operations.

## 2. Scope

### 2.1 Dependency graph (FEATURE_ENGINE.md)
- Explicit DAG over features/bodies/sketches derived from feature inputs.
- Recompute scheduling by dependency order (not blind list order) while
  list order remains the user-visible history.
- Dirty-tracking: editing a feature marks only affected subgraph dirty.

### 2.2 Feature editing
- Edit parameters of any feature → validate → recompute affected subgraph.
- Edit errors leave the document in a consistent, explicitly-marked state
  (Errored features + blocked dependents).

### 2.3 Rollback bar
- Rollback marker at any history position: only the prefix evaluates;
  viewport shows prefix state; editing beyond rollback point is handled
  explicitly (rollback-aware UX rules documented in this file's results
  section).

### 2.4 Suppression
- Suppress/unsuppress features; dependents of suppressed features get
  explicit missing-input errors (FEATURE_ENGINE.md §6), never silent skips.

### 2.5 Undo/redo
- Command-pattern undo/redo covering: document/PartStudio/body CRUD,
  feature creation/edit/suppression/reorder(if exposed), sketch edits.
- Undo restores state + recomputes affected subgraph; memory bounded
  (cap + document policy).

### 2.6 Recompute engine
- Full recompute, dirty-subgraph recompute, and recompute-on-load;
  deterministic results; ≤ 5 s for ≤50-feature documents (budget).

## 3. Implementation Tasks (checklist)

- [ ] Dependency graph construction + tests (topology of known histories).
- [ ] Dirty tracking + subgraph recompute + tests.
- [ ] Feature editing flow + recompute correctness tests.
- [ ] Rollback bar UI + prefix-evaluation tests.
- [ ] Suppression + dependent error handling tests.
- [ ] Undo/redo command layer + property tests (undo∘redo = identity on
      semantic state).
- [ ] Full/dirty/load recompute paths + determinism tests.
- [ ] Performance: ≤5 s / 50 features measured.
- [ ] Persistence: rollback marker + suppression flags persisted + round-trip.
- [ ] Docs updated.

## 4. Acceptance Criteria

| # | Criterion | Verification | Result |
|---|---|---|---|
| AC-6.1 | Dependency graph correct for a multi-feature history | graph tests | NOT TESTED |
| AC-6.2 | Editing a feature recomputes exactly the affected subgraph | dirty-set tests | NOT TESTED |
| AC-6.3 | Rollback evaluates only the prefix; UI reflects it | tests + browser check | NOT TESTED |
| AC-6.4 | Suppressed features skip evaluation; dependents error explicitly | tests | NOT TESTED |
| AC-6.5 | Undo/redo works across all editing operations; identity property holds | property tests | NOT TESTED |
| AC-6.6 | Recompute deterministic (same state → same geometry hashes/measurements) | determinism tests | NOT TESTED |
| AC-6.7 | ≤50-feature document full recompute ≤ 5 s | measurement recorded | NOT TESTED |
| AC-6.8 | Rollback/suppression state persists and reloads | round-trip tests | NOT TESTED |
| AC-6.9 | All tests pass natively; WASM build succeeds | recorded output | NOT TESTED |

## 5. Testing Requirements

- Graph/dirty-tracking unit tests; undo/redo property tests; determinism
  tests; rollback prefix invariants; recompute performance measurement.

## 6. Out of Scope

- Configurations/design tables (multiple named parameter sets).
- External references between documents.
- History reorder by drag-and-drop (expose only if cheap; otherwise defer
  and record).

## 7. Completion Record

- Date: — · Session handoff: — · Commit: —