# PHASE_4.md — Multi-Body Modeling

- **Status:** NOT STARTED
- **Dependencies:** Phase 3 COMPLETE

## 1. Objective

True Onshape-style multi-body Part Studios: explicit boolean operations
between bodies with targeting, move/copy/transform features, and real
independent body management.

## 2. Scope

### 2.1 Boolean features (body↔body)
- Union, Difference, Intersection between selected bodies (multi-tool
  support where the kernel allows).
- Body targeting UX: select tool body + target body(s) explicitly; result
  ownership rules documented (which body survives, IDs).

### 2.2 Move / Copy / Transform
- **Move:** translate/rotate a body (or feature output) by parameters.
- **Copy:** duplicate a body (independent result).
- **Transform:** general translate + rotate (and optional scale if kernel
  supports; else documented as deferred).
- All are history features with parameters; all recompute correctly.

### 2.3 Body management
- Per-body visibility toggle; rename; delete (with dependent-feature error
  handling, not silent breakage).
- Body list UI in the Part Studio panel.

## 3. Implementation Tasks (checklist)

- [ ] Boolean feature + analytic test corpus (overlap, containment,
      disjoint, tangent cases — disjoint/tangent must yield structured
      results or errors, never crashes).
- [ ] Move/Copy/Transform features + tests (positions verified
      analytically via centroids/bounding boxes).
- [ ] Body visibility/rename/delete + dependency error handling.
- [ ] Targeting UI (selection of bodies for booleans/moves).
- [ ] Body list panel UI.
- [ ] Persistence round-trip extended.
- [ ] Benchmarks: boolean ≤ 500 ms budget measured.
- [ ] Docs updated.

## 4. Acceptance Criteria

| # | Criterion | Verification | Result |
|---|---|---|---|
| AC-4.1 | Boolean union/difference/intersection between two bodies analytically correct | tests (V/A of known intersections) | NOT TESTED |
| AC-4.2 | Degenerate cases (disjoint, tangent, contained) handled with correct results or structured errors | negative/edge tests | NOT TESTED |
| AC-4.3 | Move/Copy/Transform produce analytically correct placements | centroid/bbox tests | NOT TESTED |
| AC-4.4 | Bodies remain independent: no implicit references; deleting a body errors dependents explicitly | tests | NOT TESTED |
| AC-4.5 | Visibility toggle + rename + delete functional in UI | browser walkthrough | NOT TESTED |
| AC-4.6 | Multi-body documents (≥5 bodies with mixed features) recompute correctly and persist | round-trip + recompute tests | NOT TESTED |
| AC-4.7 | Boolean ≤ 500 ms budget for moderate solids | measurement recorded | NOT TESTED |
| AC-4.8 | All tests pass natively; WASM build succeeds | recorded output | NOT TESTED |

## 5. Testing Requirements

- Boolean regression corpus (grows every future phase).
- Transform verification via analytic centroids/bounding boxes.
- Round-trip + recompute tests on multi-body documents.

## 6. Out of Scope

- Fillet/chamfer/shell/hole/pattern/mirror/draft (Phase 5).
- Assembly-level inter-document references (out of scope entirely).
- Advanced transform gizmos/visual dragging (Phase 7 UX; parameter-driven
  transforms suffice here).

## 7. Completion Record

- Date: — · Session handoff: — · Commit: —