# FEATURE_ENGINE.md — Feature Engine Design

## 1. Responsibility

Evaluate the ordered feature history of a Part Studio into up-to-date
bodies. Owns: feature registry, parameter validation, recompute scheduling,
dependency graph (Phase 6), rollback/suppression (Phase 6), error states.

## 2. Feature Catalog by Phase

| Phase | Features |
|---|---|
| 1 | Body primitives (box/cylinder) as history entries — minimal seed features |
| 2 | (Sketch objects are history entries consumed by features) |
| 3 | Extrude, Extruded Cut, Revolve, Revolved Cut; op types New/Add/Remove/Intersect |
| 4 | Boolean (body↔body), Move/Copy, Transform |
| 5 | Fillet, Chamfer, Shell, Hole, LinearPattern, CircularPattern, Mirror, Draft |
| 6 | (No new feature kinds; history mechanics: edit, rollback, suppress, recompute, undo/redo) |

## 3. Evaluation Pipeline

```text
dirty set → topological order (list order initially; DAG in Phase 6)
  → for each feature:
      validate params (errors → Errored status, stop downstream)
      execute against kernel via forge-kernel facade
      update output body IDs / topology refs
      emit events (for UI + tessellation invalidation)
```

Rules:
- A feature that errors does **not** produce geometry; downstream features
  depending on it are marked `BlockedByError`, never silently skipped.
- Recompute is deterministic: same document state → same result.

## 4. References & Topological Naming

Features reference inputs by stable IDs. Edge/face references (needed for
fillet/chamfer, Phase 5) use a **topological naming strategy** decided in
Phase 5 (ID + geometric fingerprinting is the leading approach); until then,
no feature may depend on fragile indices.

## 5. Undo/Redo (Phase 6)

- Command-pattern over document mutations; every user action is one
  undoable command.
- Undo restores document state, then triggers recompute of affected
  subgraph; it must never leave `Errored` features silently.

## 6. Rollback & Suppression (Phase 6)

- Rollback bar = evaluate history prefix only; bodies beyond rollback point
  are not computed (but not deleted).
- Suppressed features are skipped in evaluation; dependents treat their
  outputs as missing → explicit error state, not silent geometry.

## 7. Testing Obligations

- Every feature kind: positive tests with analytic expected results +
  negative tests (invalid params, impossible geometry) asserting structured
  errors.
- History invariants tested: recompute determinism, error propagation,
  (Phase 6) rollback prefix correctness.