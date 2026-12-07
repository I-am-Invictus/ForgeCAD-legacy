# PHASE_3.md — Core Feature Modeling

- **Status:** NOT STARTED
- **Dependencies:** Phase 2 COMPLETE

## 1. Objective

The four fundamental solid features operating on sketches, with Onshape-style
operation semantics (New / Add / Remove / Intersect), evaluated through the
ordered history.

## 2. Scope

### 2.1 Features (forge-features)
- **Extrude:** sketch profile (one or more closed loops) → prism along
  normal, with depth parameter (and optional direction reversal / midplane /
  up-to-face deferred unless trivial).
- **Extruded Cut:** same profile subtracted from target body/bodies.
- **Revolve:** closed profile revolved around a sketch/axis reference,
  angle parameter.
- **Revolved Cut:** subtraction variant.
- **Operation types:** New (create body), Add (union with target), Remove
  (difference), Intersect (common). Target selection rules documented and
  consistent (Onshape-like: explicit body/region targeting).

### 2.2 History integration
- Features are history entries with inputs (sketch, target bodies) and
  outputs (bodies); errors mark features `Errored` and block dependents
  (FEATURE_ENGINE.md §3).
- Recompute on parameter edit (basic; full dependency graph is Phase 6).

### 2.3 UI (functional)
- Feature creation dialogs/panels: profile selection, operation type,
  target body selection, depth/angle inputs.
- Errored features visible in the feature tree with messages.
- Viewport updates after each feature evaluation.

## 3. Implementation Tasks (checklist)

- [ ] Extrude + analytic tests (box from rectangle: V = A·d).
- [ ] Cut + tests (plate with hole: V = V_plate − V_hole).
- [ ] Revolve + tests (cylinder/torus from known profiles: analytic V).
- [ ] Revolved cut + tests.
- [ ] All four operation types with targeting rules + tests.
- [ ] Error paths: open profile, self-intersection, empty result, missing
      target → structured errors, feature Errored state.
- [ ] UI: creation flow for all features; tree status display.
- [ ] Recompute-on-edit basic flow + tests.
- [ ] Docs updated; benchmarks recorded vs. PERFORMANCE.md (≤100 ms simple).

## 4. Acceptance Criteria

| # | Criterion | Verification | Result |
|---|---|---|---|
| AC-3.1 | Extrude of a rectangular sketch produces analytically correct solid | tests (V, A, topology) | NOT TESTED |
| AC-3.2 | Extruded cut removes material correctly (incl. through-cut) | tests | NOT TESTED |
| AC-3.3 | Revolve produces analytically correct solids (cylinder, tube, sphere-from-semicircle) | tests | NOT TESTED |
| AC-3.4 | Revolved cut correct | tests | NOT TESTED |
| AC-3.5 | New/Add/Remove/Intersect all functional with correct targeting | per-op tests + UI check | NOT TESTED |
| AC-3.6 | Invalid inputs produce structured errors + Errored feature state; no fake geometry | negative tests | NOT TESTED |
| AC-3.7 | Editing a feature parameter recomputes downstream state correctly | tests + UI check | NOT TESTED |
| AC-3.8 | Features persist/reload with history intact | round-trip tests | NOT TESTED |
| AC-3.9 | Simple feature recompute ≤ 100 ms budget | measurement recorded | NOT TESTED |
| AC-3.10 | All tests pass natively; WASM build succeeds | recorded output | NOT TESTED |

## 5. Testing Requirements

- Analytic volume/area assertions for every feature × op combination that
  admits one.
- Negative/error-path suite (mandatory per AGENTS.md §4).
- History round-trip tests extended to sketch-driven features.

## 6. Out of Scope

- Fillet/chamfer/shell/hole/patterns (Phase 5), booleans between arbitrary
  bodies (Phase 4), dependency-graph recompute (Phase 6), undo/redo
  (Phase 6).

## 7. Completion Record

- Date: — · Session handoff: — · Commit: —