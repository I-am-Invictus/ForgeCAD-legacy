# SKETCH_SOLVER.md — Parametric Sketch Solver Design

## 1. Scope

2D sketches on reference planes (XY/YZ/XZ + planar faces from Phase 5+).
A sketch is a history object: geometry entities + constraints + dimensions,
solved to a consistent state, then consumed by feature operations (Phase 3).

## 2. Geometry Entities

- Line segment, arc (center + radius + angles), circle. (Spline/ellipse:
  deferred unless a phase requires them — record decision if added.)
- Every entity has stable ID; entities carry construction-geometry flag.

## 3. Constraint System

**Geometric:** coincidence, horizontal, vertical, parallel, perpendicular,
tangent, equal, symmetric, midpoint-on, point-on-curve.

**Dimensional:** distance (point-point, point-line), distance X/Y, angle,
radius, diameter. Dimensions are named parameters usable by features
(e.g., extrude depth referencing a sketch dimension is a Phase 3+ option).

## 4. Solver Approach

- Planar constraint system solved numerically (Newton-Raphson /
  Levenberg-Marquardt style over entity parameters) with:
  - **DOF analysis** reported to the user (under-constrained count;
    0 = fully constrained).
  - Explicit solver states: `Solved | UnderConstrained(n) |
    OverConstrained(conflicts) | FailedToConverge`.
  - No silent wrong geometry: contradictory systems return structured
    failures; the UI shows conflict state (Phase 2 UI is minimal but honest).
- Solver runs in Rust (`forge-sketch`), headless-tested; UI only renders
  results and sends constraint edits.

## 5. Interaction Model (Phase 2, refined in Phase 7)

- Click to place entities; drag to move (solver re-solves live within
  iteration budget); constraint/dimension creation via tool + selection.
- Snap hints (endpoint, midpoint, center) are UI-assisted, not solver
  state.

## 6. Testing Obligations

- Golden solver tests: known systems → expected solved coordinates within
  tolerance; DOF counts asserted exactly.
- Property tests (Phase 2+): random small systems never produce NaN/Inf;
  over-constrained systems always report failure, never partial silence.
- Integration: sketch → extrude (Phase 3) consumes solved sketch geometry.

## 7. Open Decisions

- Solver library vs. in-house: evaluate small Rust solver crates in
  Phase 2; in-house is acceptable and preferred if it meets §4 (record in
  Phase 2 doc).
- Iteration/time budget for live drag re-solve: set in Phase 2 with
  measurements (PERFORMANCE.md).