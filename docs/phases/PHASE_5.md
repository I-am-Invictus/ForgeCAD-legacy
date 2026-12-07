# PHASE_5.md — Advanced Features

- **Status:** NOT STARTED
- **Dependencies:** Phase 4 COMPLETE

## 1. Objective

The professional feature set: fillet, chamfer, shell, hole, patterns,
mirror, draft — each with real kernel-backed geometry and honest failure
handling on impossible selections.

## 2. Scope

### 2.1 Edge/face selection infrastructure
- Select edges/faces in the viewport for feature inputs.
- Topological naming strategy decision (FEATURE_ENGINE.md §4) — ADR if
  non-obvious; selections must survive simple upstream edits or fail
  loudly (never misapply silently).

### 2.2 Features
- **Fillet:** constant radius on selected edges; variable-radius deferred
  unless kernel-trivial.
- **Chamfer:** distance/distance-angle on selected edges.
- **Shell:** hollow a body by removing selected face(s) with wall thickness.
- **Hole:** simple cylindrical holes (depth: through/to-depth), positioned
  on planar/cylindrical faces or sketches.
- **Patterns:** linear + circular (instances, spacing/angle parameters)
  over feature sets or body features.
- **Mirror:** mirror bodies/features about a plane.
- **Draft:** draft angle on faces relative to a pull direction (if kernel
  support is insufficient, document the gap in KNOWN_LIMITATIONS and
  negotiate scope — do NOT fake it).

### 2.3 Failure handling
- Impossible fillets/chamfers (radius > geometry allows), self-intersecting
  shells, etc. → structured errors + Errored feature state.

## 3. Implementation Tasks (checklist)

- [ ] Edge/face selection + highlight in viewport.
- [ ] Topological naming decision recorded.
- [ ] Fillet + chamfer + analytic/simple-case tests (e.g., filleted box
      volume decrease matches expectation band; edge count checks).
- [ ] Shell + tests (known wall thickness → volume band).
- [ ] Hole + tests (cylinder subtraction verified).
- [ ] Linear/circular patterns + tests (instance counts, positions).
- [ ] Mirror + tests (centroid symmetry).
- [ ] Draft + tests or documented kernel gap.
- [ ] UI: per-feature selection + parameter panels; error display.
- [ ] Persistence round-trip extended; docs updated.

## 4. Acceptance Criteria

| # | Criterion | Verification | Result |
|---|---|---|---|
| AC-5.1 | Fillet on selected edges produces valid solid; volume decreases correctly | tests + topology validity | NOT TESTED |
| AC-5.2 | Chamfer correct on selected edges | tests | NOT TESTED |
| AC-5.3 | Shell with face removal + thickness produces correct hollow solid | volume-band tests | NOT TESTED |
| AC-5.4 | Hole feature (through + depth-limited) correct | tests | NOT TESTED |
| AC-5.5 | Linear + circular patterns produce correct instance counts/placements | tests | NOT TESTED |
| AC-5.6 | Mirror produces symmetric result | tests | NOT TESTED |
| AC-5.7 | Draft functional OR kernel gap documented + scope agreed (no fake) | tests or KNOWN_LIMITATIONS entry | NOT TESTED |
| AC-5.8 | Impossible operations produce structured errors; no crash, no fake geometry | negative tests | NOT TESTED |
| AC-5.9 | Selections survive upstream edits or fail loudly (naming strategy verified) | regression tests | NOT TESTED |
| AC-5.10 | All persist/reload; all tests pass natively; WASM builds | recorded output | NOT TESTED |

## 5. Testing Requirements

- Per-feature positive tests with verifiable quantities (volume bands,
  counts, centroids) — exact analytic values where feasible.
- Negative suite per feature (impossible parameters/selections).
- Topological naming regression corpus.

## 6. Out of Scope

- Variable-radius fillets/multi-body drafts (unless kernel-trivial).
- Dependency-graph recompute sophistication (Phase 6).
- Cosmetic/threading representations of holes.

## 7. Completion Record

- Date: — · Session handoff: — · Commit: —