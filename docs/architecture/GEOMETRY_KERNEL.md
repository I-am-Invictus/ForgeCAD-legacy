# GEOMETRY_KERNEL.md — Geometry Kernel Strategy

## 1. Requirement: a genuine CAD kernel (AGENTS.md §3.3)

ForgeCAD requires exact B-rep solid modeling. The kernel must provide:

**Must-have (Phases 0–5):**
- B-rep solids: vertices, edges, wires, faces, shells, solids with valid
  topology.
- Primitives and analytic surface/curve support (plane, cylinder, cone,
  sphere, torus; line, circle, arc, BSpline as needed).
- Extrusion and revolution of profiles into solids.
- Boolean operations: union, difference, intersection — robust on real
  topology, with meaningful failure reporting.
- Tessellation with configurable linear/angular deflection for rendering.
- Topology queries/iteration (faces, edges, adjacency) — needed for
  selection, fillet/chamfer edge targeting (Phase 5), and measurements.
- Compiles to `wasm32-unknown-unknown` at an acceptable binary size.

**Must-have (Phase 8):**
- STEP import/export.
- Mass properties (volume, area, centroid, inertia).

**Nice-to-have:** fillet/chamfer/shell/draft operators (Phase 5 may require
them; if the kernel lacks them, Phase 5 scope discussion + ADR needed —
do NOT fake them).

## 2. Candidate Evaluation (Phase 0 task)

| Candidate | Notes |
|---|---|
| OCCT via Rust bindings (`opencascade-rs`, `cascades`, or similar) | Most complete B-rep + STEP; largest WASM footprint; binding maturity is the risk to verify |
| OCCT via custom C→WASM build | More control over size (strip modules); more build complexity |
| Lighter/partial kernels (evaluate in Phase 0) | Only acceptable if they satisfy §1 must-haves; mesh-only or "fake boolean" approaches are disqualified |

Phase 0 produces:
1. A comparison table (feature coverage, WASM size, load time, op timings,
   license, maintenance) — recorded in the Phase 0 doc.
2. **ADR-0003** (created in Phase 0): the kernel decision with measurements.

## 3. Kernel Abstraction (`forge-kernel`)

The rest of the engine depends only on the facade, never kernel types:

```text
forge-kernel
  ├─ types: SolidId, FaceId, EdgeId, VertexId, Curve, Surface, Point3, …
  ├─ ops:   primitives, extrude, revolve, boolean(op, a, b), tessellate,
  │         measure (volume/area/centroid), topology iteration
  ├─ errors: KernelError { kind, context } — always structured
  └─ adapter: kernel-specific implementation behind the facade
```

Rules:
- Facade types are ForgeCAD-owned; adapter maps to/from kernel types.
- No kernel type may leak past `forge-kernel` (enforced by code review +
  type visibility).
- The facade must be testable natively without a browser.

## 4. Correctness Verification Strategy

- Analytic test corpus: primitives and simple ops with **exact known**
  volume/area/centroid (e.g., box 2×3×4 → V=24, A=52).
- Boolean regression corpus grows every phase (overlaps, tangencies,
  disjoint, containment, multi-tool).
- Topology validity checks after every op in debug builds.
- Tolerance policy: documented default linear deflection for tessellation;
  kernel fuzzy-tolerance values recorded when set (Phase 0).

## 5. Open Risks

- OCCT WASM size may exceed budgets (see PERFORMANCE.md) → mitigations:
  feature-stripped builds, lazy init, or fallback candidate.
- Binding API instability → pinned versions + adapter isolation.
- Boolean robustness on degenerate inputs → error propagation + fuzzing in
  Phase 8; regression corpus from Phase 0.