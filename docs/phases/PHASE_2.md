# PHASE_2.md — Parametric Sketching

- **Status:** NOT STARTED
- **Dependencies:** Phase 1 COMPLETE

## 1. Objective

Real constrained 2D sketching: geometry entities, geometric + dimensional
constraints, a solver with honest DOF reporting, and sketches that exist as
history objects ready for Phase 3 features.

## 2. Scope

### 2.1 Sketch data & solver (forge-sketch)
- Entities: line, arc, circle (+ construction flag); planar coordinate
  system on a reference plane (XY/YZ/XZ initially).
- Constraints per `docs/architecture/SKETCH_SOLVER.md` §3 (geometric set +
  dimensional set).
- Solver with states `Solved | UnderConstrained(n) | OverConstrained |
  FailedToConverge`; DOF analysis; iteration budget; no NaN/Inf escapes.
- Solver library-vs-in-house decision recorded (SKETCH_SOLVER.md §7).

### 2.2 Sketch as history object
- Sketches stored in the Part Studio; created/edited through the feature
  history; solved geometry available to consumers (Phase 3 will extrude).

### 2.3 Sketch UI (functional, not yet professional)
- Plane selection → sketch mode.
- Place entities (click/drag), select, delete.
- Create geometric constraints (via tool + entity selection) and
  dimensional constraints (distance, angle, radius/diameter).
- Live re-solve on drag within iteration budget; solver state + DOF count
  displayed honestly (under/over-constrained indicators).
- Snap hints (endpoint/midpoint/center) as UI assistance.

## 3. Implementation Tasks (checklist)

- [ ] Entity/constraint model + serialization (round-trip tested).
- [ ] DOF analysis + solver states implemented and tested.
- [ ] Golden solver test corpus (≥10 known systems with expected solutions).
- [ ] Property tests: no NaN/Inf; over-constrained always reported.
- [ ] Sketch CRUD through document/history with round-trip persistence.
- [ ] Sketch UI: plane→sketch flow, entity tools, constraint tools,
      dimension inputs, DOF/state display.
- [ ] Performance: ≤50-entity solve within 16 ms drag budget measured.
- [ ] Docs updated (SKETCH_SOLVER current state, CHANGELOG, etc.).

## 4. Acceptance Criteria

| # | Criterion | Verification | Result |
|---|---|---|---|
| AC-2.1 | Lines, arcs, circles creatable on any of the 3 origin planes | browser walkthrough + tests | NOT TESTED |
| AC-2.2 | All §3 geometric constraints functional | per-constraint tests + UI check | NOT TESTED |
| AC-2.3 | Distance/angle/radius dimensional constraints drive geometry | tests + UI check | NOT TESTED |
| AC-2.4 | DOF reported correctly (0 = fully constrained) on golden systems | golden tests assert exact DOF | NOT TESTED |
| AC-2.5 | Over-constrained/contradictory systems report failure; never fake geometry | negative tests + UI state | NOT TESTED |
| AC-2.6 | Sketches persist and reload with solved geometry | round-trip tests | NOT TESTED |
| AC-2.7 | Drag re-solve meets 16 ms budget for ≤50 entities | measurement recorded | NOT TESTED |
| AC-2.8 | All tests pass natively; WASM build succeeds | recorded output | NOT TESTED |

## 5. Testing Requirements

- Golden corpus + property tests (SKETCH_SOLVER.md §6).
- Persistence round-trip for sketches.
- Browser verification of the sketch workflow (documented steps or E2E).

## 6. Out of Scope

- Splines/ellipses (unless decided otherwise in-session, with ADR note).
- 3D sketches, sketches on non-planar faces.
- Driving dimensions referenced by features (Phase 3+ consideration).
- Professional UX polish (Phase 7).

## 7. Completion Record

- Date: — · Session handoff: — · Commit: —