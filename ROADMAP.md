# ROADMAP.md — ForgeCAD Implementation Roadmap

Nine phases (0–8), executed one per session, in strict order. Each phase has
a detailed specification in `docs/phases/PHASE_N.md` with full scope, tasks,
and acceptance criteria. This file is the index and dependency map.

**Rules (from `AGENTS.md` §5):** only one phase is actively implemented at a
time; a phase may not be considered complete until every acceptance criterion
is evaluated PASS; phases complete in separate sessions.

---

## Dependency Graph

```text
Phase 0 (Technical Foundation)
   └─> Phase 1 (Application Foundation)
          ├─> Phase 2 (Parametric Sketching) ──> Phase 3 (Core Features)
          │                                          └─> Phase 4 (Multi-Body)
          │                                                   └─> Phase 5 (Advanced Features)
          │                                                          └─> Phase 6 (Parametric History)
          │                                                                 └─> Phase 7 (Professional UI)
          └───────────────────────────────────────────────────────────────────┴─> Phase 8 (Engineering & Release)
```

Phase 8 depends on the modeling capabilities of Phases 1–6 but can begin its
export/measurement work as soon as solid bodies exist (Phase 1+); full
completion requires Phase 7 UI for measurement tooling.

---

## Phase Summary

### Phase 0 — Technical Foundation
**Status:** COMPLETE (2026-12-07, ADR-0003; see `docs/phases/PHASE_0.md` §7)
**Goal:** De-risk the entire stack before building product features.
- Evaluate Rust geometry kernel candidates (OCCT-based and alternatives).
- Prove Rust → WASM → browser execution end to end.
- Demonstrate B-rep solid creation, extrusion, and Boolean operations via the
  chosen kernel.
- Demonstrate browser rendering (tessellated B-rep in Three.js).
- Produce a kernel decision ADR with measured data (binary size, load time,
  operation timings).
**Spec:** `docs/phases/PHASE_0.md` · **Dependencies:** none.

### Phase 1 — Application Foundation
**Status:** COMPLETE (2026-12-07, commit `d078d42c2f3a40083a535a96de3d61f89892ca74`; see `docs/phases/PHASE_1.md` §4 and `sessions/SESSION_2026-12-07_PHASE-1.md`)
**Goal:** A minimal but real CAD document workflow.
- Document model: Document → multiple Part Studios → multiple independent
  solid bodies.
- Feature tree data structure with one shared ordered history per Part
  Studio.
- Browser viewport: orbit/pan/zoom, selection highlight.
- Document persistence: versioned format, save/load round-trip.
**Spec:** `docs/phases/PHASE_1.md` · **Dependencies:** Phase 0.

### Phase 2 — Parametric Sketching
**Goal:** Constrained 2D sketching that later features consume.
- 2D sketch geometry (lines, arcs, circles) on reference planes.
- Geometric constraints and dimensional constraints.
- Constraint solver with degrees-of-freedom reporting.
**Spec:** `docs/phases/PHASE_2.md` · **Dependencies:** Phase 1.

### Phase 3 — Core Feature Modeling
**Goal:** The four fundamental solid features.
- Extrude, Extruded Cut, Revolve, Revolved Cut.
- Operation types: New / Add / Remove / Intersect.
**Spec:** `docs/phases/PHASE_3.md` · **Dependencies:** Phase 2.

### Phase 4 — Multi-Body Modeling
**Goal:** True multi-body Part Studios (Onshape-style).
- Boolean operations between bodies (with body targeting).
- Move / Copy / Transform features.
- Independent body management (visibility, suppression-ready structure).
**Spec:** `docs/phases/PHASE_4.md` · **Dependencies:** Phase 3.

### Phase 5 — Advanced Features
**Goal:** The professional feature set.
- Fillet, Chamfer, Shell, Hole.
- Linear and circular patterns, Mirror, Draft.
**Spec:** `docs/phases/PHASE_5.md` · **Dependencies:** Phase 4.

### Phase 6 — Parametric History
**Goal:** A real history-based modeler.
- Explicit dependency graph over features.
- Feature editing with downstream recompute.
- Rollback bar, feature suppression, recompute engine.
- Undo/redo across all editing operations.
**Spec:** `docs/phases/PHASE_6.md` · **Dependencies:** Phase 5.

### Phase 7 — Professional Interface
**Goal:** SolidWorks/Onshape-class usability.
- Onshape-style document/tab/feature-tree interface.
- SolidWorks-style viewport controls (middle-mouse orbit, context menus).
- Customizable keyboard shortcuts, resizable panels, tooltips.
- Professional visual design pass.
**Spec:** `docs/phases/PHASE_7.md` · **Dependencies:** Phase 6.

### Phase 8 — Engineering and Release
**Goal:** Ship-quality engineering.
- STEP import/export, STL export, OBJ export.
- Measurement tools and mass properties.
- Performance optimization against budgets (`docs/architecture/PERFORMANCE.md`).
- Reliability testing (fuzzing/soak of kernel + document round-trips).
**Spec:** `docs/phases/PHASE_8.md` · **Dependencies:** Phases 1–7.

---

## Status Table

| Phase | Name | Status | Acceptance |
|---|---|---|---|
| 0 | Technical Foundation | COMPLETE (2026-12-07) | 10/10 PASS |
| 1 | Application Foundation | COMPLETE (2026-12-07) | 8/8 PASS |
| 2 | Parametric Sketching | NOT STARTED (next) | pending |
| 3 | Core Feature Modeling | NOT STARTED | pending |
| 4 | Multi-Body Modeling | NOT STARTED | pending |
| 5 | Advanced Features | NOT STARTED | pending |
| 6 | Parametric History | NOT STARTED | pending |
| 7 | Professional Interface | NOT STARTED | pending |
| 8 | Engineering and Release | NOT STARTED | pending |

Status values: `NOT STARTED` / `IN PROGRESS` / `BLOCKED` / `COMPLETE`.