# ForgeCAD vs. SolidCraft — Architecture and Migration Assessment

**Date:** 2026-12-07
**Purpose:** Evidence-based comparison of the two local repositories to decide the foundation for a personal, browser-based, Onshape-style parametric CAD application.
**Method:** Read-only source inspection of both repositories, live build/test execution, and a scripted end-to-end mechanical-part workflow on SolidCraft. Neither repository was modified; both working trees are clean and were left untouched.

**Evidence labels used throughout:**

- **[V]** — Verified directly: I read the code/file or ran the command and observed the result in this session.
- **[P]** — Project claim: stated by a project's own docs/README/roadmap; plausible but not independently re-confirmed here.
- **[I]** — Inferred: my reasoning from verified evidence; labeled as judgment, not fact.
- **[U]** — Unverified assumption: could not be checked in the available time; flagged explicitly.

---

## 1. Executive Summary

**Recommendation: Fork SolidCraft as the engineering foundation (Option B), keep its browser build, and adapt — not replace — its UI. Abandon ForgeCAD's implementation but keep three of its assets: its Onshape-shaped document-model design (as a reference), its React/Three.js frontend code (as the later "custom frontend" option), and its session/governance discipline.**

The decisive facts:

1. **ForgeCAD's kernel (truck) cannot reach the product goal.** truck has no fillet, chamfer, shell, draft, or mass properties, rejects coplanar booleans, panics on coincident solids, and has no STEP support. ForgeCAD's own ADR-0003 and KNOWN_LIMITATIONS.md (KL-005/006/007) document this and schedule a "mandatory kernel re-evaluation gate" before Phase 5 — with the OCCT fallback **unbuildable to `wasm32-unknown-unknown` on this arm64 host** (four verified failure chains). Sketch-driven modeling produces coplanar/coincident geometry constantly; truck fails exactly there. **[V]**

2. **SolidCraft already solved the hard 60%** — and I verified it live, not just by reading docs. On this host, its sketch solver (832 tests), document model (2,593 tests), and a full scripted workflow — constrained sketch → extrude → fillet → through-cut → circular pattern → parameter edit → downstream recompute → STEP export → STEP re-import — produced **analytically exact geometry** (re-imported B-rep volume matched the closed-form value to 4+ decimals; mesh volume within 0.007%). **[V]**

3. **SolidCraft followed ForgeCAD's exact trajectory and got past the blocker.** SolidCraft's own first commit (2026-10-07) is "M0: truck-based kernel with local fillets and chamfers"; it replaced truck with a vendored, safe-Rust B-rep kernel (solidcore, a port of NVIDIA's Apache-2.0 SMLib) within weeks, and now carries ~5.0M lines of Rust, 49k+ tests, a custom STEP stack, assemblies, and a CI-enforced browser/WASM build. **[V]**

4. **The one genuine mismatch is the document model.** SolidCraft has no "Part Studios": one design = one shared feature timeline + a component tree. ForgeCAD's `Document → PartStudios → bodies → shared history` matches the target exactly. But ForgeCAD's model sits on a kernel that cannot execute the features; SolidCraft's model is a workflow difference that can be bridged pragmatically (design-per-Part-Studio + a workspace-level document concept) without touching its 293k-LOC document crate. **[V]**

5. **SolidCraft's honest weaknesses are real but bounded:** 22 tracked known-failing kernel edge-case tests, a 2-month-old agent-driven codebase moving extremely fast (format v80 + pending migrations), drawings and sheet metal early, egui-based UI (Rust, not React), and a separate brand license on name/logo/icon artwork (fine for a personal fork; replace artwork if you rebrand). **[V]**

**Estimated effort to a personal Onshape-style workflow on the SolidCraft foundation: ~4–8 person-weeks** for the workspace/document mapping, UI customization pass, and browser validation (±50%). Continuing ForgeCAD to the same place: **~6+ months with a hard kernel dead-end risk** (Option A). A SolidCraft engine + custom React frontend (Option C): **~3–5 months**, only worth it after the engine workflow is proven and the egui UI becomes a real constraint.

---

## 2. Repository State

### 2.1 ForgeCAD — `/home/nmc220/code/ForgeCAD`

| Field | Value | Evidence |
|---|---|---|
| Branch / HEAD | `main` @ `b71397d` "Phase 2 stopping point" | [V] `git log` |
| Working tree | Clean; nothing uncommitted | [V] `git status --porcelain` (empty) |
| Commits | 8 total, **all dated 2026-12-07** (bootstrap → Phase 2 stop point) | [V] |
| Remote | `git@github.com:I-am-Invictus/ForgeCAD.git`; local `main` not ahead of `origin/main` | [V] |
| Scale | 7 Rust crates, **8,516 LOC** Rust; web app 1,989 LOC TS + 453 LOC E2E | [V] `wc -l` |
| Phase | Phase 2 (Parametric Sketching) **in progress**: Rust side complete (116 tests), WASM sketch commands + sketch UI + E2E + perf remaining | [V] code + `sessions/SESSION_2026-12-07_PHASE-2.md` |
| Tests | **116/116 pass** (re-run this session) | [V] `cargo test --workspace` |
| WASM | Builds: 498,407 B gzipped (re-run this session) | [V] `scripts/build-wasm.sh` |

Note: `PROJECT_STATUS.md` claims Phase 2 work is "uncommitted" — **stale**; it is committed as `b71397d`. [V]

### 2.2 SolidCraft — `/home/nmc220/code/solidcraft`

| Field | Value | Evidence |
|---|---|---|
| Branch / HEAD | `main` @ `643b185a3f` (merge #28070) | [V] |
| Working tree | Clean | [V] |
| Commits | **32,063**, spanning **2026-10-07 → 2026-12-07 (~2 months)**; 8,467 merge commits; PR numbers to #28086 | [V] `git log`, first commit `dafce1f4e2` |
| Remote | `git@github.com:tangency-labs/solidcraft.git`; local not ahead | [V] |
| Scale | **5,017,244 LOC** Rust (crates + solidcore + apps + xtask); 61 crates in `crates/`, 20 in `solidcore/crates/`, 5 apps | [V] `find | xargs cat | wc -l` |
| Version | 0.57.0; tag `v0.57.0-nightly.20261207.194.1`; daily releases [P] | [V] tag exists; [P] cadence |
| Nature | Extremely high-velocity, agent-driven development (AGENTS.md routes work through `.agents/skills/*`; `docs/roadmap-detail.md` budgets remaining work in "agent hours") | [V] |
| Tests | ~33,869 `#[test]` in `crates/` + ~15,556 in `solidcore/` [V-count via agent grep]; oracle **90/90** (`docs/oracle.md`; README's "75 of 76" is stale) [V-doc, P-run]; 22 known-failing + 7 quarantined tests, CI-enforced [V] |

### 2.3 Host environment

| Field | Value |
|---|---|
| OS / arch | Linux 6.8.12 (Tegra), **aarch64**, 14 cores, 122 GB RAM, 695 GB free |
| Rust | system 1.100.1 (`~/.cargo/bin`); SolidCraft pins **1.99.1** via `rust-toolchain.toml` (auto-installed by rustup this session — environment change only, no repo change) |
| Targets | `aarch64-unknown-linux-gnu`, `wasm32-unknown-unknown`, `wasm32-wasip1(-threads)` |
| Node | v18.19.1 system; v20.18.1 at `~/.local/node20` (ForgeCAD ADR-0005) |
| wasm-bindgen | 0.2.130 |

---

## 3. Architecture Overview

### 3.1 SolidCraft layering (verified against `docs/architecture.md` and crate deps)

```mermaid
flowchart TD
    subgraph Apps
        DESKTOP[solidcraft<br/>desktop egui+wgpu]
        CLI[solidcraft-cli<br/>headless: run/script/recipe/<br/>oracle/kernel-cases/mcp]
        WEB[solidcraft-web<br/>same app compiled to WASM<br/>trunk, WebGPU+WebGL2]
    end
    subgraph L5[L5 presentation]
        UIEGUI[ui-egui 685k LOC<br/>thin shell over Session]
        GPU[gpu path tracer<br/>desktop-only]
        MCP[mcp]
    end
    subgraph L4[L4 session]
        ENGINE[engine 698k LOC<br/>everything is a command<br/>991 commands, undo/redo, selection]
    end
    subgraph L23[L2-L3 document and IO]
        DOC[doc 293k LOC<br/>timeline 105 FeatureKinds,<br/>parameters/expressions, incremental eval,<br/>persistent naming, components/joints]
        IO[io 85k LOC<br/>design/sc, STL, OBJ, STEP, IGES,<br/>3MF, glTF, DXF, gerber, URDF...]
        CADMPEG[cadmpeg<br/>FreeCAD/Rhino/USD bridge]
    end
    subgraph L01[L0-L1 kernel and solver]
        SKETCH[sketch 70k LOC<br/>LM solver, profiles]
        KERNEL[kernel router]
        KAPI[kernel-api<br/>Backend trait, Brep records]
        KSOLID[kernel-solidcore 130k LOC]
        SMLIB[smlib safe wrapper]
        SC[solidcore ~2.2M LOC<br/>NVIDIA SMLib port, Apache-2.0<br/>boolean/blend/offset/sweep/tess/step]
    end
    subgraph Shared[shared, toolkit-free]
        UIKIT[ui-kit, theme, panel-layout,<br/>viewport, viewport-gpu, ui-text...]
    end

    DESKTOP --> UIEGUI --> ENGINE
    WEB --> UIEGUI
    CLI --> ENGINE
    ENGINE --> DOC
    DOC --> IO --> CADMPEG
    DOC --> KERNEL
    KERNEL --> KAPI
    KERNEL --> KSOLID --> SMLIB --> SC
    SKETCH --> DOC
    UIEGUI --> UIKIT
```

Enforcement: `cargo xtask layers` + `xtask/kernel-coupling.txt` (shrink-only) guarantee no app crate touches solidcore except through `kernel-api`/`kernel`/`kernel-solidcore`; a second kernel (`kernel-probe`, boxes) and an experimental OCCT backend exist to prove the seam is real. [V] `docs/design/kernel-layer.md`, `crates/kernel/src/lib.rs`

### 3.2 ForgeCAD layering (verified against code)

```mermaid
flowchart TD
    REACT[web/src React 19 + TS<br/>Viewport.tsx Three.js<br/>controls.ts orbit/pan/zoom/select]
    WASM[forge-wasm 587 LOC<br/>WasmKernel + Engine API<br/>no sketch commands yet]
    FEAT[forge-features 304 LOC<br/>box/cylinder only]
    DOC[forge-doc 1,369 LOC<br/>Document -> PartStudios<br/>-> bodies -> shared history]
    SKETCH[forge-sketch 3,044 LOC<br/>LM solver, rank DOF,<br/>19 constraints, 4 entity kinds]
    FK[forge-kernel 302 LOC<br/>GeometryKernel trait 14 methods]
    TRUCK[forge-kernel-truck 593 LOC<br/>truck adapter, panic-catching,<br/>edge dedup, tessellated volume/area]
    TRUCKCRATE[(truck crates.io<br/>Apache-2.0)]

    REACT --> WASM --> FEAT --> FK --> TRUCK --> TRUCKCRATE
    DOC --> SKETCH
    FEAT --> DOC
```

Key structural difference: ForgeCAD's document model is Onshape-shaped but its feature layer contains only box/cylinder primitives — **there is no way to make anything from a sketch yet** (Phase 3 not started). [V] `crates/forge-features/src/lib.rs:129-154`

---

## 4. Feature Comparison Matrix

Maturity labels: **T** = implemented + tested · **P** = partial · **X** = not implemented · **Pl** = planned only.

| Capability | ForgeCAD | SolidCraft | Evidence |
|---|---|---|---|
| B-rep kernel (exact surfaces, topology) | truck adapter, limited | solidcore (SMLib port): analytic + NURBS, heal, HLR | [V] both |
| Booleans | works, **fails on coplanar/coincident** (KL-005) | SSI pipeline; 22 tracked edge-case failures | [V] ForgeCAD tests; [V] SC `tests/KNOWN_FAILING_TESTS` |
| Extrude / cut / revolve | **X** (Phase 3) | T (oracle 04/05/06/21; my workflow) | [V] |
| Sweep / loft / coil | **X** | T (oracle 16/17; 1 known-failing wedge) | [V] |
| Fillet / chamfer | **X** — truck cannot (KL-006) | T incl. variable/spline radius; known corner/G2 failures | [V] |
| Shell / draft / hole / thread | **X** | T (oracle 09/21/18; cosmetic + modelled threads) | [V] |
| Patterns / mirror / split / combine | **X** | T (oracle 10–15, 22) | [V] |
| Sketch: lines/arcs/circles | T (57 tests) | T (832 tests run here) | [V] |
| Sketch: splines/ellipses/conics/text/3D | **X** | T (`crates/sketch`: nurbs, conic, text, profiles3d) | [V] |
| Sketch constraints | 19 kinds, rank DOF, redundancy-as-report | ~16 dimension types + full geometric set, redundancy/conflict detection | [V] both |
| Feature history / incremental rebuild | placeholder (`FeatureStatus` variants; full re-eval per mutation) | T: per-feature recompute on change, digests, caches | [V] `forge-wasm/src/lib.rs:516`; [V] `doc/src/eval.rs` |
| Rollback / suppression | **X** | T: `Document::marker`, `Feature::suppressed`, timeline UI | [V] |
| Undo / redo | **X** (Phase 6) | T: command-level undo (`edit.undo`/`edit.redo` seen in tests) | [V] |
| Persistent naming / topo references | UUID ids only; **no TNP handling**; truck unshared edges (box=24 edges) | T: history-based names (`F<feature>:side:...`), lineage, naming corpus | [V] `forge-kernel-truck/src/lib.rs:349`; [V] `doc/src/naming.rs` |
| Parameters / expressions / configurations | **X** | T: unit-aware expressions, dep graph, cycle detection, config tables | [V] |
| Multi-body | model exists (bodies, no geometry interaction) | T: bodies, combine, targets | [V] |
| Assemblies / joints / motion | **X** (deliberately out of scope) | P→T: rigid/revolute/slider/cylindrical/pin-slot/planar/ball, limits, drives, motion studies, interference, exploded views, URDF/MJCF; ROADMAP "4 of 19 pieces" (2026-10-25, stale) | [V] `doc/src/assembly.rs`, `joints.rs`, `dynamics/` |
| Drawings | **X** (out of scope) | P: sheet/symbol machinery landing on main; view DXF export; ROADMAP "3 of 21" (stale); 2 known-failing drawing tests | [V] `feature-drawing`, recent merges |
| STEP export | **X** (Phase 8) | T: custom AP203/AP242 writer — **verified round-trip here** | [V] my workflow |
| STEP import | **X** | T: custom ISO 10303 reader; Import base feature; conformance+regression corpora | [V] `solidcore-step`; [V] `tests/step-conformance` |
| IGES / STL / OBJ / 3MF / glTF / DXF | STL-ish via tessellation only (no exporters wired) | T: all, plus gerber/excellon/URDF/VRML/point clouds | [V] `crates/io` |
| FreeCAD/Rhino import | **X** | T via cadmpeg (FCStd sketches/pads/fillets rebuilt as features) | [P]/[V] crate exists |
| Mass properties | tessellation-integration (approximate for curved, KL-006) | T: exact B-rep (smlib) — verified: 46,385.3098 mm³ on re-import | [V] |
| Tessellation | truck linear deflection only | T: display plans, GPU compute + CPU fallback | [V] |
| Undo of kernel panics / error hygiene | panic-catching adapter → structured errors | no-unwrap/no-panic lints in solidcore; typed BackendError; honest KNOWN_FAILING gate | [V] both |
| Browser build | T: wasm32-unknown-unknown, 498 KB gz, React+Three.js UI | T: same app → wasm (trunk), WebGPU+WebGL2 fallback, JS API, nightly CI wasm+browser smoke; local wasm compile verified here (§8.5) | [V] both |
| Native desktop app | **X** (browser-only by design) | T: eframe+wgpu | [V] |
| Cloud / collaboration / PDM | **X** | **X** (single-user local files; autosave/recovery) | [V] |
| MCP / CLI / scripting | **X** | exists (991 commands over MCP/CLI/control channel) — **not a priority per your brief; credited only where it enabled my headless workflow verification** | [V] |

---

## 5. Geometry Kernel Assessment

### 5.1 What solidcore actually is

- A **vendored Rust port of NVIDIA's SMLib** (the B-rep kernel behind USD BRep), pinned upstream v1.0.1 (`3fd5b95`), **Apache-2.0**, in `solidcore/` with its own LICENSE/NOTICE/ATTRIBUTION. It "started as a port" and now diverges: generic rolling-ball blends and procedural sweep are designed in-house. [V] `solidcore/ATTRIBUTION.md`, `solidcore/README.md`
- Workspace lints `unsafe_code = "forbid"`, deny unwrap/expect/panic. [V] `solidcore/Cargo.toml`
- `solidcore-kernel` alone is ~1.19M LOC (blend, boolean, curve, surface, topology, intersect/SSI, HLR, mass, heal, nurbs, develop). [V]
- The seam: `kernel-api` defines a `Backend` trait family + `Brep` exchange records + typed errors; `kernel` is a router that names no kernel; `kernel-solidcore` is the only shipping adapter. A boxes-only second kernel (`kernel-probe`) and an experimental **OCCT 8.0.1 backend** (LGPL, dynamically linked, off in every shipped build; measured 24/30 cases, fails the naming gate on 179/185 corpus designs) prove the seam is real. [V] `docs/design/kernel-layer.md`, `docs/kernel-support.md`, `vendor/occt-capi/README.md`

### 5.2 Capabilities relevant to your feature list

| Area | Implementation | Evidence |
|---|---|---|
| Booleans | dedicated surface-surface-intersection pipeline (`solidcore-ssi`, `solidcore-kernel/src/intersect`) | [V] |
| Fillets/chamfers/corners | generic rolling-ball blend (`solidcore-blend` 227k LOC) | [V] `solidcore/docs/generic-blend.md` |
| Shell/thicken | `solidcore-offset` 77k LOC | [V] |
| Sweep/loft/coil/threads | `solidcore-sweep` 40k LOC | [V] |
| Healing/stitching | `solidcore-kernel/src/heal` | [V] |
| Mass properties | exact B-rep via smlib (`crates/smlib/src/measure.rs`) | [V]; confirmed numerically in §8.2 |
| HLR (drawing hidden-line) | `solidcore-kernel/src/hlr` | [V] |
| Tessellation | watertight display plans, compute-shader evaluated w/ CPU fallback (`solidcore-tess`, `viewport-gpu`); claimed 65 ms for 78 reference bodies [P] | [V] structure |
| STEP | own ISO 10303-21/-42/-242 reader + AP203/AP242 writer; rejects unsupported geometry rather than approximating | [V] `solidcore-step`, `solidcore-step-export`; [V] round-trip here |

### 5.3 Robustness — the honest picture

**Strengths [V]:**
- Test infrastructure is exceptional: `tests/oracle` 90/90 cases with analytic or FreeCAD-computed references (volume, area, COM, bbox, Hausdorff surface distance); `tests/kernel-cases` 2,497 corpus files; solidcore goldens (424k LOC of expected outputs); SSI corpus (122); STEP conformance (18) + regressions (32); naming corpus; hostile-input fuzz over every command; CLI corpus of old-design reopenings.
- `tests/KNOWN_FAILING_TESTS` is a **CI-enforced honesty gate**: 22 listed failures (each with a tracking issue) + 7 quarantined; a listed test that *passes* also fails CI. Failures are kernel edge cases: tangent revolve cuts, G2 corner patches, loft wedges on shared edges, shell refusals on crossing cylinders, fillet-fit-to-point, round-into-round.
- My own workflow run (§8.2) exercised pad/fillet/cut/pattern/STEP with analytically exact results.

**Weaknesses [V]:**
- 22 known-failing kernel tests exist *today on main*. `solidcore/AGENTS.md` itself says: "The switch came with bugs: not everything that worked before works now, and users meet those failures every day."
- The custom STEP stack is a differentiator **and** a maintenance burden (one person's fork owns it).
- The OCCT experiment shows the team knows the limits of their kernel and is measuring against a reference.

**Comparison to ForgeCAD's truck adapter [V]:** ForgeCAD's adapter is careful engineering *around* a weaker kernel: it catches truck panics (coincident solids → `NotSimpleWire`), converts coplanar-boolean `None` results into structured errors (but the operations still **fail**), deduplicates truck's unshared edges by quantization (box = 24 edges instead of 12), and computes volume/area by divergence theorem over the tessellation (approximate for curved faces). These are real fixes to real defects — but they document the ceiling: **no fillet/chamfer/shell/draft exists in truck at all** (KL-006), and the coplanar/coincident failures (KL-005) are precisely the configurations that sketch-driven extrude/cut workflows generate routinely. ForgeCAD's own ADR-0003 schedules a mandatory kernel re-evaluation before Phase 5, with the OCCT fallback blocked on this host (KL-007: four verified `wasm32-unknown-unknown` failure chains for cadrum/OCCT on arm64).

**Historical note [V]:** SolidCraft's first commits (2026-10-07) used *truck* ("M0: truck-based kernel with local fillets and chamfers"; kernel moved from monstertruck to truck, per commit `a97af44979`), then replaced it with vendored solidcore (commit `5508487156`, "Kernel: build from the vendored SolidCore and mirror it back"). SolidCraft lived ForgeCAD's Phase-0→5 trajectory in weeks and reached a kernel that can actually do fillets. This is the single strongest data point in the assessment: **the truck ceiling is not theoretical, it is the reason SolidCraft moved.**

**Verdict [I]:** SolidCraft's kernel is mature enough to build on for a personal CAD application, with eyes open about the 22 tracked edge cases (none block the common sketch→extrude→cut→fillet→pattern→STEP workflow; all are documented and tracked). ForgeCAD's kernel cannot deliver the product without a kernel replacement that is itself blocked on this host.

---

## 6. Sketch Solver Assessment

### 6.1 SolidCraft (`crates/sketch`, ~70k LOC) [V]

- **Algorithm:** clean-room Levenberg–Marquardt with per-constraint residuals, finite-difference Jacobians, damped Gauss–Newton **per connected component**, DOF by rank analysis (Gaussian elimination).
- **Constructive pre-seed** (cites Owen 1991, Fudos & Hoffmann 1997): loci intersections + rigid-cluster decomposition place points before iterating, preserving prior orientation so dimension edits don't fold/mirror sketches. This is a genuinely sophisticated touch most hobby solvers lack.
- **Geometry:** lines, arcs, circles, ellipses, conics, fit/control NURBS splines (periodic C2 closed), text with fonts, 3D sketch curves, freeform offsets, wire ops (fillet/blend/modify/solve).
- **Constraints:** coincident, point-on-curve, H/V, parallel, perpendicular, tangent, curvature (G2), equal, concentric, collinear, midpoint, symmetry, fix; ~16 dimension types (linear, aligned, radius, diameter, angle, arc length, slot…). Over-constraint **refusal** (`redundancy.rs`); fully-constrained turns black; rank gives remaining DOF.
- **Profiles:** automatic closed-region detection incl. holes (`profiles.rs`).
- **Persistence:** sketches are timeline features in `doc` (format-versioned).
- **Tests:** 28 colocated test files (redundancy, wire_solve, least_motion, continuation, cursor_target…); **821 + 11 tests pass on this host** (§8.1).
- **Gaps [P]:** ROADMAP lists "Sketching: 12 of 50 pieces done" (dated 2026-10-25) — breadth gaps (snapping, some dimension types), not solver-core gaps.

### 6.2 ForgeCAD (`crates/forge-sketch`, 3,044 LOC + 1,540 test LOC) [V]

- **Algorithm:** Levenberg–Marquardt, dense central finite-difference Jacobians, damped normal equations with Marquardt scaling, Gaussian elimination w/ partial pivoting, 200-iteration budget, stall detection, NaN/Inf guards at every step.
- **DOF:** rank-based (`dof = n_vars − rank(J)`), redundancy surfaced separately; `OverConstrained` means *contradiction*, redundant-but-consistent solves fine (ADR-0006 — well-argued semantics).
- **Coverage:** 4 entity kinds (point, line, circle, arc), 19 constraint kinds (12 geometric + 7 dimensional), 3 origin planes, cascade constraint deletion, drag entry point (`move_entity` validates before committing).
- **Tests:** 57 (20 golden with **exact DOF assertions**, 4 property tests with deterministic PRNG, 7 serialization round-trips). Two genuine bugs found and fixed during development, documented ("do not reintroduce").
- **Limits [V]:** no splines/ellipses/conics/text/3D; FD Jacobian is O(n_vars × n_equations) per iteration (fine ≤50 entities per the Phase 2 budget, but no analytic Jacobians or sparse solve for large sketches); circle-circle tangency external-only; angle constraint line-line only.

### 6.3 Verdict [I]

Both are real solvers with correct DOF semantics — ForgeCAD's is disciplined and honest for its scope; SolidCraft's is ~20× deeper in geometry coverage, has constructive seeding that makes dimension edits stable, redundancy/conflict detection, and 3D sketches. Neither is "Onshape-grade" (no production-scale robustness corpus of the kind commercial kernels carry), but SolidCraft's is the only one of the two that can feed splines/ellipses/conics into downstream features. **The sketch solver is not where the decision turns — the kernel and document model are — but SolidCraft's solver removes ~2–3 months of work either way.**

---

## 7. Parametric History and Persistent Naming

### 7.1 SolidCraft [V]

- **Incremental rebuild:** `doc/src/eval.rs` — "a feature is recomputed only when it, a parameter it uses, or an earlier feature changed"; per-component ancestor-chain digests, rebuild-cache budgets, ABA-safe placement reuse (`placement_reuse.rs`), parallel eval (`eval_parallel.rs`), eval cost tests (`eval_cost_tests.rs`).
- **Rollback/suppress:** `Document::marker` ("features at or after this index are rolled back"), `Feature::suppressed`; timeline editing UI.
- **Persistent naming:** `doc/src/naming.rs`, `persistent_name/`, `history_names.rs`, `lineage.rs` — faces named from kernel-reported exact history (`F<feature>:side:<curve>`), edges named by their faces, geometric fallback explicitly flagged *unverified*; split pieces disambiguated by neighbours. A naming corpus exists (`xtask/naming_corpus.rs`).
- **Live confirmation (§8.2):** after a thickness edit, the fillet feature's stored edge references (`F2:side:l2|F2:side:l3` — "edge between side l2 and side l3 of feature F2") resolved to the *same four vertical edges* and the whole timeline recomputed to an analytically exact volume. Under a larger width change, picks re-resolved per documented "nearest edge" semantics and the design still rebuilt **consistently from its stored references** — no corruption, no silent invalidation. [V]
- **Caveat [V]:** ROADMAP M5 notes history-naming is done "except through sheet-metal/plastic/surface features" — the exotic feature families are the naming weak spots.

### 7.2 ForgeCAD [V]

- UUID identity throughout (ids never reused) is a solid foundation, but there is **no topological naming handling**: features reference bodies by UUID and outputs by index; truck's unshared edges (box = 24 edges) make face/edge-based references fragile by design until the kernel gate. `FeatureStatus::{UpToDate, RecomputeNeeded, Errored}` exist as Phase 6 placeholders; every mutation currently triggers a **full kernel rebuild** (`forge-wasm/src/lib.rs:516`). No rollback bar, no suppression, no undo/redo (Phase 6).

### 7.3 Verdict [I]

This is the "major long-term risk" area you flagged, and the gap is stark: SolidCraft has a designed, tested, history-based naming system with a live corpus; ForgeCAD has not started (Phase 6) and its kernel actively works against good naming (unshared edges). Rebuilding TNP handling on truck would be research; on solidcore it is already engineering done.

---

## 8. Build and Test Results (all run this session, 2026-12-07)

### 8.1 SolidCraft — crate tests

| Command | Result | Time |
|---|---|---|
| `cargo test -p solidcraft-sketch` | **832 passed, 0 failed, 12 ignored** (821 lib + 1 analysis_levels + 10 cursor_target) | ~build+44 s |
| `cargo test -p solidcraft-doc` | **2,593 passed, 0 failed, 14 ignored** | 5 m 52 s build, 96 s run |
| `cargo build -p solidcraft-cli` (debug) | success | **15 m 19 s** (14 cores, cold target dir) |

Toolchain: pinned 1.99.1 auto-installed by rustup (repo `rust-toolchain.toml`); no repo files changed. [V]

### 8.2 SolidCraft — representative mechanical part workflow (the key evidence)

Scripted via `solidcraft-cli run` (command scripts are the same command registry the UI, CLI, MCP, and browser JS API all execute). Script at `/tmp/opencode/wf/workflow.json` (outside both repos):

**Part:** 80×50×8 plate; parameters `width/depth/thickness/hole_d`; constrained base sketch (center rectangle, coincident-to-origin, two parameter-driven dimensions); extrude; R5 fillet on the 4 vertical corner edges; bolt hole (circle on an offset plane, 3 dimensions incl. parameter-driven position) cut through-all; **circular pattern ×4** about Z; STEP + STL export.

| Step | Result | Evidence |
|---|---|---|
| 1. Build v1 (all 22 commands) | **clean, 0 warnings**; Pad 6.3 ms, Fillets 9.7 ms, Cut 21.5 ms, Pattern 39.7 ms | [V] `results_v1.json` |
| 2. v1 geometry correctness | STL mesh volume **30,925.56 mm³** vs analytic **30,923.54 mm³** (Δ 0.007% = tessellation of curved fillet/hole faces) | [V] computed from `part_v1.stl` |
| 3. Edit earlier dimension: `--param thickness=12mm` → full re-run + save | **clean**; all downstream features recomputed; mesh volume **46,388.65** vs analytic **46,385.31** (Δ +3.34, 0.007%) | [V] `results_v2.json`, `part_v2.stl` |
| 4. Fillet references after edit | persisted edge names still the 4 vertical edges (`F2:side:l2|F2:side:l3`, …) | [V] `script design_v2.sc` |
| 5. STEP export | valid AP242 ISO-10303-21, mm units, 31,939 B | [V] `part_v2.step` header |
| 6. **STEP re-import** (`run --in part_v2.step`) | kernel-measured B-rep volume **46,385.3098 mm³** — matches analytic 46,385.31 to 4+ decimals; 14 faces / 36 edges / 24 vertices; **0 open bodies skipped**; mass 59.8 g | [V] run output |
| 7. Robustness probe: `--param width=100mm` (pick points no longer on the intended edges) | all steps clean; fillet picks resolved to *nearest* edges per documented semantics (horizontal bottom edges, not vertical corners); design rebuilt **consistently from stored persistent references**; no crash/corruption | [V] `results_v3.json`, `script design_v3.sc` |

**What this proves [V]:** constrained sketching → feature modeling → parametric edit → incremental recompute → persistent naming → STEP round-trip works end-to-end on this host with analytically correct geometry.

**What it does not prove [I]:** GUI interactive behavior (this was headless); tangent/degenerate kernel edge cases (the 22 known failures); large-assembly performance; WebGPU rendering on real hardware.

**Step 7 lesson [V/I]:** point-based edge picks in *scripts* are resolved at build time against current geometry; under large parameter changes they can land on different edges than intended. The system handled it honestly (consistent rebuild, no silent corruption), and GUI users clicking actual edges don't hit this — but any future automation layer should re-resolve picks or use face/feature references.

### 8.3 SolidCraft — browser/WASM build

- CI evidence [V]: `.github/workflows/ci.yml` runs a wasm build + browser smoke "up to 45 minutes… nightly and in [merge groups]"; `cargo xtask wasm` checks **every layer/shared library crate + the web app** for `wasm32-unknown-unknown` (verified in `xtask/src/main.rs:768-792`); `web-size` budget enforced; pages workflow builds the web app with trunk.
- Local build [V]: `cargo build -p solidcraft-web --target wasm32-unknown-unknown` **succeeded on this arm64 host in 14 m 06 s** (0 errors); runtime browser smoke test not performed here — see §8.5.
- Rendering [V]: wgpu — WebGPU where available, **WebGL2 fallback** (`?webgl` flag); service worker offline PWA; compute worker for Forms. `docs/building.md:31`.

### 8.4 ForgeCAD — build/test status

| Command | Result |
|---|---|
| `cargo test --workspace` @ `b71397d` | **116 passed, 0 failed** (matches the recorded Phase 2 claim exactly) [V] |
| `scripts/build-wasm.sh` | success; **498,407 B gzipped**; tree clean afterwards (output in gitignored `web/public/pkg`) [V] |
| Web E2E (Playwright) | **not re-run** this session; last recorded run `web/test-results/.last-run.json` = passed (before the Phase 2 commit); 7 tests covering AC-1.1…1.8 [V-file, P-run] |
| Sketch in browser | **not reachable**: zero sketch commands in `forge-wasm`, zero "sketch" references in `web/src` / `web/e2e` [V-grep] |

### 8.5 Outcome: local WASM web build — SUCCESS

`cargo build -p solidcraft-web --target wasm32-unknown-unknown` (toolchain 1.99.1, this arm64 host):

- **Finished in 14 m 06 s, 0 errors** (47 warnings, all `unused_imports`-class), producing `target/wasm32-unknown-unknown/debug/solidcraft-web.wasm` (1.12 GB — **debug profile, unoptimized**; the shipped web build uses the `web-release` profile for size, per `docs/building.md:34`). [V]
- This confirms the entire engine + UI stack (including solidcore, kernel-solidcore, viewport-gpu, ui-egui, engine, doc) **compiles for `wasm32-unknown-unknown` on this host** — the prerequisite for the browser app. [V]
- **Not verified here:** runtime behavior in a browser (no trunk installed; the debug artifact is not serveable in reasonable time; headless smoke testing was out of scope for this read-only assessment). Upstream CI runs a nightly wasm build + browser smoke test [V-workflow, P-green], and ForgeCAD's Phase 0 handoff proves headless chromium + SwiftShader works on this class of host. **A local browser smoke test (build release with trunk, serve, open, render) is the first action of milestone M1** (§14.8). [I]

---

## 9. Document Model Comparison (Onshape compatibility)

### 9.1 Target

```
Document
├── Part Studio A  (origin + reference geometry, N bodies, ONE shared ordered history)
├── Part Studio B  (same shape)
├── Assembly       (instances of parts, mates)
└── Drawings       (views of parts/assemblies)
```

### 9.2 ForgeCAD — exact match [V]

`crates/forge-doc/src/document.rs:26,110`: `Document { id, name, part_studios: Vec<PartStudio> }`, `PartStudio { id, name, features: Vec<Feature>, bodies: Vec<Body>, reference }` — one shared ordered history per studio, bodies with provenance, invariants (ownership, orphan bodies, dangling outputs) tested. `each_part_studio_has_its_own_history` and `part_studios_are_independent` are named tests. **This is the target model, verified in code.** The problem is not the model — it is everything underneath it (kernel, features, history engine: all still to come).

### 9.3 SolidCraft — different but adjacent [V]

- **Zero hits for "part studio" repo-wide** (grep). The model is: **one document = one design = one shared ordered feature timeline** (`features: Vec<Feature>`, 105 `FeatureKind` variants, `doc/src/document.rs:1277`) **+ a component tree** (`components: Vec<Component>`, root = the design, each feature tagged `component: u64`, each component authored in its own frame) **+ occurrences** (instances with 4×4 transforms) **+ assemblies** (joints between occurrences, `doc/src/assembly.rs`, `joints.rs`).
- Bodies are *produced by* features (named, rename-reservation), not stored independently.
- Drawings, named views, canvases, point clouds, materials, BOM, welds all live on the same Document.

So SolidCraft is "one Part Studio that also contains its own assembly tree," per design file.

### 9.4 Bridging options [I — judgment]

| Option | What it means | Effort | Risk |
|---|---|---|---|
| **(a) File-level mapping** *(recommended start)* | "Part Studio" = one SolidCraft design (its timeline IS the studio's shared history — exactly the right shape per studio). "Document" = a workspace/folder concept in the UI + file layer grouping designs, with one design serving as the assembly (SolidCraft occurrences/joints already place instances). No Rust doc-crate surgery. | ~1–2 person-weeks (UI + workspace file format + navigation) | Low. Workflow deviation from Onshape: cross-studio references (a sketch in studio A used by studio B) are not native; Onshape itself discourages heavy cross-studio dependency, and assemblies reference *parts*, which the assembly design does. |
| **(b) True multi-timeline doc** | Split `Document.features` into per-Part-Studio timelines inside `solidcraft-doc`; format migration; engine/UI/naming changes throughout. | ~4–8 person-weeks **minimum**, high regression risk in a 293k-LOC crate with 2,593 tests | High. Touches eval, naming, lineage, format, undo, UI. |
| **(c) Force-fit avoidance** | Adopt SolidCraft's single-timeline model as-is and retrain the workflow (one design per part; folders for organization). | ~0 | Workflow won't feel Onshape-like; you said document organization matters. |

**Recommendation [I]:** start with (a). It preserves Onshape-*shaped* workflow at the user level (document → tabs of part studios → assembly → drawings) with SolidCraft's proven engine underneath, and it is reversible: if (a) ever hurts, (b) can be attempted later against a fork that has proven its workflow. Do **not** begin with (b) — that is the "force the model into an Onshape structure and undermine the architecture" trap your brief warns about.

One open question for (a) [U]: whether SolidCraft's assembly component tree can instance *another design file's* geometry (external part reference) or only internal components. `library.export` and component machinery suggest paths exist; not verified this session. If external references are missing, the workspace layer can copy/insert geometry as a starting point (Onshape's "insert part" is effectively this with links).

---

## 10. UI and Browser Assessment

### 10.1 SolidCraft's UI architecture [V]

- **One UI, two targets:** the desktop app and the web app are *the same Rust/egui code* compiled natively or to `wasm32-unknown-unknown` (eframe web runner, wgpu: WebGPU + WebGL2 fallback). There is no separate web-native UI. `typescript/` is **not** a UI layer — it is a TSX→`.sc` parametric-modelling compiler driving the CLI/MCP.
- `ui-egui` (685k LOC, 525 files) is deliberately "a thin shell over `Session`": panels read engine state, act through commands; nothing owns design data.
- `ui-kit` (98k LOC) draws everything (tabs, icons, ribbon, browser tree, start page) **from plain data** and returns chosen actions — components are toolkit-swappable *by design* (`docs/layers.md` §2).
- `theme` = token contract (light/dark, colour-vision modes); `panel-layout` = dock/floating placement with **no egui dependency**; `viewport-egui` embeds the GPU viewport in egui paint callbacks; `ui-registry` records widget handles/rects for UI tests and the control channel.
- Command system: "everything is a command" (991 registered commands, `docs/features.md`); command palette; scripts/CLI/MCP/control channel/browser JS API (`window.solidcraft.execute/request/commands/inspect`) all execute the **same command ids** with the same undo history.
- Existing Onshape-adjacent UI: workspace tabs, browser tree (components/bodies), timeline with folders + rollback bar, ribbon, view compass, start page, feature dialogs.

### 10.2 ForgeCAD's UI architecture [V]

- React 19 + TS strict + Vite 6.4 + Three.js 0.187; 1,989 LOC in `web/src`.
- Real assets: typed WASM bridge with error normalization (`engine.ts`), CAD +Z-up → Three +Y-up handled at a root group, **raycaster click-to-select with drag guard**, data-driven mouse bindings (SolidWorks-like: middle=orbit, Shift+middle=pan, Ctrl+middle=zoom, right=pan, wheel=zoom), spherical camera with programmatic orbit/pan/zoom/fit for tests, FS Access persistence with fallback, `window.__forge` test-hook surface, 7 Playwright E2E tests with a documented React-settle race fix.
- Functional-minimal by phase design: toolbar, sidebar, feature tree, error banner. No sketch UI yet.

### 10.3 Your six questions, answered [I unless marked]

1. **Can SolidCraft's UI be customized without fighting its architecture?** Yes, moderately. The data-driven ui-kit + token theme + panel-layout seam are exactly the places layout/interaction customization happens, and the "thin shell over Session" rule means UI changes don't touch the engine. The cost is working in a 685k-LOC Rust/egui codebase (AI-assisted navigation mitigates this) and learning egui idioms.
2. **How hard is an Onshape-style document/Part-Studio workflow?** The *engine* side is easy under mapping (a) (§9.4): the work is UI navigation + a workspace file concept, not kernel/doc surgery. The *timeline/browser/tabs* already exist in SolidCraft's UI; remapping their meaning (design → Part Studio tab, workspace → Document) is customization, not invention.
3. **Could you retain most of SolidCraft's UI while changing layout/interactions?** Yes — that is what the ui-kit/theme/panel-layout seams are for. You would keep viewport, selection, commands, dialogs, timeline; restyle/rearrange chrome, tabs, navigation.
4. **Would replacing its UI with React be sensible?** Not *now*. It is the Option C path: feasible (the command registry is a clean seam; `xtask wasm` proves engine-layer crates compile to wasm; ForgeCAD's React viewport/controls/bridge code is reusable), but it means rebuilding sketch canvas, feature tree, dialogs, selection UX from scratch — months — before you have any Onshape parity. Keep it as a later option, enabled by the command seam, not a starting bet.
5. **Is there a clean way to expose the Rust engine to a separate browser frontend?** Yes, three verified seams: (i) the browser JS API (`window.solidcraft.*`) already exists; (ii) the control channel (`crates/control`, loopback JSON-lines, token auth) is designed for external control; (iii) a headless engine-wasm build is CI-proven at the crate level (every layer/shared crate checks for `wasm32-unknown-unknown`; `solidcraft-cli` proves headless engine operation). A dedicated "engine-only wasm + custom JS API" crate would be new but small work (~1–2 person-weeks [I]).
6. **Least expensive long-term architecture to maintain?** Fork SolidCraft, keep its UI, customize toward your workflow; revisit a React frontend only if/when the egui UI becomes the binding constraint. Every month you spend rebuilding UI instead of using the engine is a month without CAD.

### 10.4 Browser experience comparison [V/P]

| | ForgeCAD | SolidCraft |
|---|---|---|
| WASM engine size | 498 KB gz (box/cylinder/sketch only) | full desktop app in wasm; size budget enforced by `xtask wasm-size` [V]; actual number [U] |
| Rendering | Three.js (WebGL) | wgpu WebGPU + WebGL2 fallback; GPU tessellation plans w/ CPU fallback; path tracer is desktop-only |
| Offline/PWA | no | service worker + PWA manifest [V] |
| Interaction | orbit/pan/zoom/select only | full: selection, snapping, compass, ribbon, dialogs, timeline [V] |
| CI-verified in browser | 7 local Playwright tests (E2E suite exists; last run passed) | nightly CI wasm build + browser smoke [V-workflow files, P-green] |

---

## 11. License and Dependency Assessment

### 11.1 SolidCraft [V]

| Component | License | File |
|---|---|---|
| All code (incl. UI kit, theme) | **MIT OR Apache-2.0** (your choice) | `LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE` |
| **Branding & artwork**: SolidCraft name, logo, app icon, brand kit (`assets/branding`, `assets/icons/app`), interface icon SVG masters (`crates/look/icons/design/svg`) | **Separate SolidCraft Brand Licence** (`LicenseRef-SolidCraft-Brand`): "may be used, changed and contributed to **as part of SolidCraft**; using them in anything else needs the maintainers' written permission" | `LICENSE-BRAND`, `NOTICE` |
| solidcore (kernel) | Apache-2.0, © 2020-2026 NVIDIA (SMLib port, upstream v1.0.1 `3fd5b95`; OCCT translators/USD/Hydra/Python bindings explicitly NOT used) | `solidcore/LICENSE`, `solidcore/ATTRIBUTION.md`, `NOTICE` |
| `vendor/occt-capi` (experimental, never shipped) | LGPL-2.1+exception, dynamically linked, off in every build | `vendor/occt-capi/README.md` |
| Vendored untessellator (mesh-fit) | copied unchanged from untessellator-rs | `crates/feature-mesh-fit/src/lib.rs` header [P-license] |
| Third-party deps | enumerated in generated `THIRD-PARTY-LICENSES.txt`; clean-room rule: no GPL/LGPL/AGPL code ever read (enforced by `cargo xtask licences --check`) | `AGENTS.md`, `scripts/ci` |

**Personal-use reading [I]:** forking SolidCraft for a personal app is squarely within MIT/Apache for all code. The brand license matters only if you (a) rename/rebrand the app or (b) ship it publicly under your own identity — then replace the name/logo/icon SVG masters with your own artwork (the ui-kit draws icons from data; `look` holds the masters). For a private personal tool: keep or replace as you like; the practical constraint is redistribution, which you don't plan.

### 11.2 ForgeCAD [V]

- **No LICENSE file exists** anywhere in the repo; `README.md:53`: "License: TBD (decided no later than Phase 8)"; no crate carries a `license` field.
- truck crates (Apache-2.0, crates.io); vendored three.js (MIT, `web/vendor/LICENSE`); cadrum/OCCT evaluated but not adopted.
- Fine for personal use; blocks any distribution decision until Phase 8.

---

## 12. MCP / CLI / Integrations (brief — not a priority per your brief)

SolidCraft carries MCP server, Rhai scripting, a control channel, a CLI, and a TSX→CAD compiler. **None of this earns extra credit** for your goals, with one exception that materially benefited this assessment: the CLI's headless command execution (`run`/`script`/`recipe`/`oracle`) is what made the §8.2 workflow verification possible at all — the same capability will serve future automated regression testing of your fork (e.g., re-run the workflow script on every change). Nothing in the MCP/CLI stack needs to be preserved or developed for the CAD product itself; it is dormant infrastructure you can ignore. ForgeCAD has none of this and needs none.

---

## 13. Three-Strategy Comparison

### Option A — Continue ForgeCAD (truck kernel, React frontend)

**What you keep:** exact Onshape document model; React/TS/Three.js UI you may prefer; disciplined governance; 116 green tests.
**What you must still build:** Phases 3–8 — *all* solid modeling (extrude/cut/revolve → multi-body → fillet/chamfer/shell/hole/patterns → history/undo/rollback → STEP/mass properties) *plus* the kernel gate *plus* TNP handling *plus* sketch UI/WASM/E2E to finish Phase 2.
**The blocker [V]:** Phase 5 requires fillet/chamfer/shell — truck has none (KL-006); the documented fallback (OCCT) cannot build to `wasm32-unknown-unknown` on this arm64 host (KL-007, four failure chains, "task zero" per ForgeCAD's own docs); coplanar/coincident booleans fail today (KL-005) and sketch-driven workflows generate them constantly. Replacing the kernel inside ForgeCAD = writing/porting a B-rep kernel = the thing SolidCraft already has.
**Effort [I]:** Phases 3–4 ~2–4 person-weeks (on a kernel that can't do the rest); kernel gate = open-ended (months, possibly impossible on-host); to Onshape-lite parity realistically **6+ months with high probability of a dead end**. Feature coverage ceiling: truck-limited.
**Risks:** kernel dead-end (severe); solver scale (FD Jacobian, ≤50 entities); no TNP; solo-maintained format v1.
**Maintainability:** excellent process, tiny codebase, but the process is currently governing a product that cannot be built on its chosen kernel.

### Option B — Fork SolidCraft wholesale, customize toward Onshape

**What you keep:** verified engine (kernel, solver, history, naming, STEP, assemblies-partial, tessellation), working browser build, working UI you said you like, 49k+ tests, oracle/corpus infrastructure, CLI for headless regression.
**What you must change:** workspace/document mapping (§9.4a, ~1–2 person-weeks); UI customization pass for Onshape-style navigation/tabs/feature-tree emphasis (est. 2–4 person-weeks [I]); drawings are early (you are years from needing more than they have); sheet metal/weldments/etc. are breadth you can ignore.
**Fork dynamics [I]:** upstream moves ~500 commits/day-equivalent (32k in 2 months) with format churn (v80 + `pending/`). A personal fork should **pin and cherry-pick deliberately** (pull upstream monthly-ish for kernel/solver fixes; do not track daily). Design files saved by newer upstream versions may not open in your pin — acceptable for personal use; your own format migrations stay under your control.
**Effort [I]:** **~4–8 person-weeks** to a personalized Onshape-style workflow (±50%), then ongoing customization at your pace.
**Risks:** 22 known kernel edge-case failures (tracked, non-blocking for common workflows); egui/Rust UI learning curve; fast-moving upstream (mitigated by pinning); brand license if you rebrand publicly (replace artwork); single-maintainer bus factor of upstream (mitigated: you fork).
**Maintainability:** good — the layering is enforced by xtask, tests are massive, and the codebase is agent-navigable by construction.

### Option C — SolidCraft engine + custom frontend (React/Three.js)

**What it is:** keep `kernel`/`doc`/`sketch`/`engine` as a headless wasm library; build (or reuse ForgeCAD's) React frontend over a new JS command API; Three.js renders tessellated meshes.
**Feasibility [V seams, I plan]:** the seams are real — `xtask wasm` CI-proves every engine-layer crate compiles to wasm32; the browser JS API and control channel already exist; `solidcraft-cli` proves headless operation; ForgeCAD's `web/src` (viewport, controls, bridge pattern, E2E harness) is reusable scaffolding. Missing: a dedicated engine-only wasm crate (~1–2 person-weeks), mesh/plan transfer to Three.js (tessellation plans are GPU-compute-oriented; CPU fallback exists — needs verification in wasm, ~1–2 person-weeks [U]), and then **rebuilding the entire UI** (sketch canvas with constraint UX alone is 4–8 person-weeks; feature tree, dialogs, selection, picking, units, navigation…).
**Effort [I]:** **~3–5 person-months** to parity-with-SolidCraft-UI, and that UI would be *worse* than SolidCraft's on day one.
**Risks:** integration seam unproven at this granularity; you lose all UI investment; picking/selection against wasm engine state is fiddly; you become the maintainer of both frontend and engine integration.
**When it makes sense:** later — if the egui UI becomes a hard constraint, or if you specifically want the React stack long-term. The command registry keeps this option alive at all times; nothing you do in Option B closes it.

### Summary table [I]

| | A: Continue ForgeCAD | B: Fork SolidCraft | C: SC engine + custom FE |
|---|---|---|---|
| Effort to Onshape-style personal CAD | 6+ months, kernel dead-end risk | **4–8 person-weeks + ongoing customization** | 3–5 person-months |
| Geometry capability today | box/cylinder only | full feature set (verified) | full (via SC engine) |
| Kernel risk | **severe** (truck ceiling, OCCT blocked on-host) | moderate (22 tracked edge cases) | moderate (same engine) |
| Browser experience | working but minimal | working, full desktop UI in wasm | to be built |
| Onshape workflow fit | doc model exact; product missing | doc model bridged via mapping (a); UI customizable | whatever you build |
| Maintainability | high process, dead-end tech | good, enforced layering, fast upstream | you own everything |
| Long-term debt | kernel replacement debt | fork divergence (manageable by pinning) | integration + UI debt from day 1 |

---

## 14. Final Recommendation

**Foundation: SolidCraft (fork). Strategy: Option B now, Option C kept as a future option, ForgeCAD's code abandoned but its three assets retained.**

1. **Which foundation?** SolidCraft. It is the only one of the two that can execute the product you described, and I verified the core workflow end-to-end on your own hardware (§8.2) rather than trusting its README.
2. **Abandon ForgeCAD's implementation?** Yes — its kernel choice (truck) is a documented dead end for your feature list, and its own ADR-0003/KNOWLEDGE limitations agree. **Retain:** (a) the `forge-doc` document-model design as the reference for your workspace/Part-Studio mapping; (b) `web/src` (React/Three.js viewport, controls, bridge, E2E harness) as the seed for a future Option C frontend; (c) the session/handoff/ADR discipline — apply it to the fork; it is the best process asset either repo has.
3. **Fork SolidCraft wholesale?** Yes — fork `tangency-labs/solidcraft` at a pinned commit (e.g., current `main` `643b185a3f`), rename the remote, and pull upstream deliberately (kernel/solver/test fixes) rather than tracking daily.
4. **Retain SolidCraft's interface?** Yes, initially. You said you like it; it is data-driven and customizable by design (§10). Customize toward Onshape workflow (document tabs → Part Studio tabs, workspace navigation, feature-tree emphasis) over weeks, not months. Revisit React only if egui becomes the binding constraint.
5. **Essential changes for the Onshape-style workflow:**
   - Workspace/document layer: one workspace = a set of designs (Part Studios) + one assembly design + drawings; UI navigation over it (§9.4a).
   - UI customization pass: tabs, browser tree semantics, feature tree prominence, keyboard/mouse workflow alignment.
   - A regression workflow: keep a CLI-runnable script (like §8.2) that exercises sketch→extrude→cut→fillet→pattern→edit→STEP→re-import, run on every fork change.
   - Replace brand artwork if/when you rebrand (icon SVG masters, name, logo) — license-driven, trivial work.
6. **What NOT to change (risk avoidance):**
   - Do not split `solidcraft-doc` timelines into per-Part-Studio histories (Option 9.4b) — that is the invasive rewrite; do the file-level mapping first and only revisit with evidence.
   - Do not replace or wrap the kernel (`kernel-api`/`kernel`/`kernel-solidcore` seam is sound; the OCCT experiment shows they measured alternatives).
   - Do not "fix" the 22 known-failing kernel tests as a first task — they are tracked upstream edge cases; your fork inherits them as accepted limitations.
   - Do not chase upstream daily merges — pin, cherry-pick, own your format migrations.
   - Do not build the React frontend before the engine workflow is proven in the existing UI.
7. **Biggest remaining technical risks:**
   - Kernel edge-case failures on *your* parts (22 tracked; add your own cases to a local corpus early).
   - Fork divergence from a fast-moving upstream (mitigate: pin + deliberate cherry-picks; your changes concentrated in UI/workspace layers, which upstream also refactors — budget merge conflicts).
   - File-format churn (v80 + `pending/`): your pin defines your format; upstream migrations you skip are migrations you own.
   - Assembly/drawing maturity below Onshape (joints exist and are good; top-down skeleton/flex and full drawings are future work — acceptable for personal use).
   - wasm runtime behavior on this arm64 host: the full web app compiles for `wasm32-unknown-unknown` here (§8.5, verified); a local browser smoke test (trunk release build + serve + render) is untested and is the first milestone item.
8. **First implementation milestone:**
   **M1 — "Prove the browser path on this host":** run the SolidCraft web build locally (`cargo build -p solidcraft-web --target wasm32-unknown-unknown`, then serve via trunk/static server), open it in a browser on this machine, confirm WebGPU-or-WebGL2 rendering, and rebuild the §8.2 part **through the UI** (sketch → extrude → fillet → cut → pattern → edit a dimension → recompute). Only after M1 passes, start M2 (workspace/document mapping).

### Migration strategy (preserving ForgeCAD's vision, not its code)

1. **Pin & fork** SolidCraft `main` @ `643b185a3f` → your repo (e.g., `ForgeCAD-v2` or keep the name; replace brand artwork if renamed).
2. **M1 browser proof** (above). Add the §8.2 workflow script as a repo-level regression asset (`regression/workflow.json` + a `run-regression` script using the CLI).
3. **M2 workspace layer** — designs-as-Part-Studios + workspace grouping + Onshape-style navigation in the UI; assembly design as the document's assembly element. (~1–2 person-weeks.)
4. **M3 UI customization pass** — tabs/feature-tree/selection/shortcuts toward your daily-driver workflow. (~2–4 person-weeks, iterative.)
5. **M4 gap closure as needed** — drawings basics, assembly ergonomics, any kernel edge cases you actually hit (file upstream-worthy fixes into your fork's corpus).
6. **Carry over ForgeCAD assets deliberately:** `forge-doc` model as design reference; `web/src` parked for a future Option C; governance docs (handoff/ADR/phase protocol) re-initialized for the fork.
7. **Do not port ForgeCAD code** (truck adapter, forge-sketch, forge-features) — SolidCraft's equivalents are strictly stronger; porting would import the kernel ceiling you are escaping.

---

## 15. Proposed Next Steps (concrete, in order)

1. Run a browser smoke test on this host: trunk release build of `solidcraft-web`, serve, open, confirm rendering (the wasm compile itself is already verified — §8.5). *(hours)*
2. Create the fork: push `solidcraft` mirror to your GitHub; pin `643b185a3f`; write an initial ADR capturing this assessment's decisions (kernel accepted w/ known failures; mapping (a); UI retained; upstream cherry-pick policy). *(hours)*
3. Add `regression/workflow.json` (the §8.2 script, paths made relative) + a `scripts/run-regression.sh` that builds the CLI and runs it with `--param-check strict`. *(hours)*
4. M1: serve the web build, verify rendering + rebuild the part through the UI; document results in a handoff. *(1–3 days)*
5. M2 design doc: workspace file format, design↔Part-Studio mapping, assembly-design conventions, navigation UX — one ADR + one phase doc, ForgeCAD-style. *(1–2 days)*
6. Then implement M2. *(1–2 person-weeks)*

---

## Appendix A — Key file index (for follow-up reading)

**SolidCraft**
1. `docs/design/kernel-layer.md` — kernel seam and decisions
2. `crates/kernel-api/src/lib.rs` — Backend contract (34 modules)
3. `crates/doc/src/document.rs` — `Document` (:6530), `Feature` (:5955), `FeatureKind` (:1277, 105 variants)
4. `crates/doc/src/eval.rs` — incremental timeline evaluation
5. `crates/doc/src/naming.rs`, `lineage.rs`, `history_names.rs` — persistent naming
6. `crates/sketch/src/lib.rs` (+ `solver.rs`, `redundancy.rs`) — solver design
7. `crates/engine/src/lib.rs` — command registry/session model
8. `solidcore/README.md`, `solidcore/ATTRIBUTION.md` — kernel origin/status
9. `apps/solidcraft-web/src/main.rs`, `Trunk.toml` — browser build
10. `tests/KNOWN_FAILING_TESTS`, `docs/oracle.md` — honest robustness picture
11. `docs/architecture.md`, `docs/layers.md` — layering and enforcement
12. `LICENSE-BRAND`, `NOTICE` — branding/license boundary
13. `xtask/src/main.rs:768-792` (`cmd_wasm`) — wasm check scope

**ForgeCAD**
1. `crates/forge-sketch/src/solver.rs` (980 LOC) — LM solver, rank DOF
2. `crates/forge-kernel-truck/src/lib.rs` (593 LOC) — adapter, degeneracy handling
3. `crates/forge-doc/src/document.rs` (507 LOC) — the Onshape-shaped model
4. `crates/forge-wasm/src/lib.rs` (587 LOC) — WASM boundary
5. `docs/decisions/ADR-0003-geometry-kernel-truck.md` — kernel decision + Phase 5 gate
6. `docs/decisions/ADR-0006-sketch-solver-approach.md` — solver semantics
7. `KNOWN_LIMITATIONS.md` — KL-005/006/007/008
8. `sessions/SESSION_2026-12-07_PHASE-2.md` — current state
9. `web/src/viewport/Viewport.tsx`, `controls.ts` — reusable frontend assets

**This assessment's artifacts (outside both repos):** `/tmp/opencode/wf/workflow*.json`, `results_v*.json`, `part_v*.step/.stl`, `design_v*.sc`, build logs `/tmp/opencode/sc-cli-build.log`, `/tmp/opencode/sc-web-build.log`.

---

*Report generated 2026-12-07. Neither repository was modified; both working trees verified clean before and after this investigation (build artifacts confined to gitignored `target/`, `web/public/pkg/`, and `/tmp/opencode/`).*