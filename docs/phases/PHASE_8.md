# PHASE_8.md — Engineering and Release

- **Status:** NOT STARTED
- **Dependencies:** Phases 1–7 COMPLETE (full modeling + UI capability)

## 1. Objective

Ship-quality engineering: interoperability formats, engineering tools
(measurements, mass properties), performance optimization against budgets,
and reliability hardening.

## 2. Scope

### 2.1 Interoperability
- **STEP export/import** (AP203/AP214 per kernel capability — record which):
  solids in, solids out; round-trip tests (export → re-import → compare
  volume/area/topology within tolerance).
- **STL export** (binary + ascii option; tessellation settings exposed).
- **OBJ export** (with normals; materials deferred).

### 2.2 Engineering tools
- **Measurements:** distance (point/edge/face), angle, radius/diameter
  probes; minimum-distance between bodies if kernel-supported.
- **Mass properties:** volume, surface area, centroid, moment of inertia
  tensor (density parameter, default documented).

### 2.3 Performance optimization
- Measure against all PERFORMANCE.md budgets; optimize where missed
  (tessellation caching, mesh reuse, recompute scheduling, WASM memory).
- Record before/after numbers; regressions blocked per PERFORMANCE.md §4.

### 2.4 Reliability
- **Fuzzing:** document loader + kernel op inputs (cargo-fuzz or harness
  equivalent) with crash triage; seed corpus committed (small).
- **Soak tests:** long automated sessions (scripted workflows repeated N
  times) checking for leaks/degradation (WASM heap growth monitored).
- Error-path audit: every user workflow has a defined failure message.

### 2.5 Release engineering
- Production build pipeline (optimized WASM, asset pipeline).
- Version tagging scheme + CHANGELOG release entry.
- License decision (currently TBD in README) — decide and record.
- Known-limitations final review; document honest release notes.

## 3. Implementation Tasks (checklist)

- [ ] STEP export + import + round-trip tests.
- [ ] STL export (+ settings) + tests (watertightness check where feasible).
- [ ] OBJ export + tests.
- [ ] Measurement tools UI + engine API + tests.
- [ ] Mass properties API + UI panel + tests (analytic cases: box, cylinder).
- [ ] Performance pass: all budgets measured; misses optimized or documented.
- [ ] Fuzz harness + triage log; soak script + results recorded.
- [ ] Production build + version tag + release CHANGELOG entry.
- [ ] License decided + README/NOTICE updated.
- [ ] Docs final pass (ARCHITECTURE, KNOWN_LIMITATIONS, ROADMAP status).

## 4. Acceptance Criteria

| # | Criterion | Verification | Result |
|---|---|---|---|
| AC-8.1 | STEP round-trip preserves solids within documented tolerance | automated tests | NOT TESTED |
| AC-8.2 | STL export produces valid meshes (verifiable counts/watertightness for simple solids) | tests | NOT TESTED |
| AC-8.3 | OBJ export valid (parses back, geometry matches) | tests | NOT TESTED |
| AC-8.4 | Measurements correct on analytic cases (distances/angles/radii) | tests + UI check | NOT TESTED |
| AC-8.5 | Mass properties correct on analytic cases (box/cylinder V, A, centroid, inertia) | tests | NOT TESTED |
| AC-8.6 | All PERFORMANCE.md budgets met or misses explicitly documented with plans | measurement tables in handoff | NOT TESTED |
| AC-8.7 | Fuzzing runs without unresolved crashes (or crashes triaged + fixed/documented) | fuzz log | NOT TESTED |
| AC-8.8 | Soak test shows no unbounded memory growth / degradation | recorded results | NOT TESTED |
| AC-8.9 | Production build works from clean checkout using documented commands | clean-room run recorded | NOT TESTED |
| AC-8.10 | Full test suite green; version tagged; release notes written | recorded output + tag | NOT TESTED |

## 5. Testing Requirements

- Format round-trip suites; analytic measurement/mass-property tests;
  fuzz + soak infrastructure; clean-room build verification.

## 6. Out of Scope

- Assemblies (permanently out of scope unless roadmap changes + ADR).
- Cloud/collaboration, mobile, native packaging.
- Drawings/2D documentation output.

## 7. Completion Record

- Date: — · Session handoff: — · Commit: — · Tag: —