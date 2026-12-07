# Executive Summary — ForgeCAD vs. SolidCraft

**Full report:** `docs/SOLIDCRAFT_COMPARISON.md` · **Date:** 2026-12-07 · **Read-only investigation; neither repo modified.**

## Decision

**Fork SolidCraft (`/home/nmc220/code/solidcraft` @ `643b185a3f`) as the foundation. Keep its UI. Abandon ForgeCAD's implementation — but keep its document-model design (as reference), its React/Three.js frontend (as a future option), and its session/governance discipline.**

## Why — the five facts that decide it

1. **ForgeCAD's kernel is a dead end for your product.** truck has no fillet/chamfer/shell/draft/mass-properties/STEP, fails coplanar booleans, panics on coincident solids. ForgeCAD's own docs (ADR-0003, KL-005/006/007) schedule a kernel re-evaluation before Phase 5 — and the OCCT fallback **cannot build to wasm32 on this arm64 host** (4 verified failure chains). Sketch-driven extrude/cut produces coplanar geometry constantly. **[Verified]**

2. **SolidCraft's engine works — proven live on this host, not just claimed.** I ran its headless CLI through a full workflow: constrained sketch → extrude → R5 fillets → through-cut → circular pattern ×4 → **parameter edit (thickness 8→12 mm) with clean downstream recompute** → STEP export → **STEP re-import whose kernel-measured B-rep volume (46,385.3098 mm³) matched the closed-form analytic value to 4+ decimals** (14 faces, 0 open bodies). Sketch crate: 832 tests pass. Doc crate: 2,593 tests pass. **[Verified]**

3. **SolidCraft walked ForgeCAD's exact path and got past the blocker.** Its first commit (2026-10-07) is "M0: truck-based kernel"; it replaced truck with solidcore (vendored NVIDIA SMLib port, Apache-2.0, safe Rust, ~2.2M LOC kernel) within weeks. It now has 32,063 commits / ~5.0M LOC Rust in 2 months, 49k+ tests, a custom STEP stack, assemblies with joints/motion, and a CI-enforced browser/WASM build (WebGPU + WebGL2 fallback). **[Verified]**

4. **The one real mismatch — document model — is bridgeable without surgery.** SolidCraft has no "Part Studios": one design = one shared timeline + component tree + joints. ForgeCAD's `Document → PartStudios → bodies → shared history` matches your target exactly, but sits on a dead-end kernel. Recommended bridge: **"Part Studio" = one SolidCraft design; "Document" = a workspace layer grouping designs + one assembly design** (~1–2 person-weeks of UI/file work, no changes to its 293k-LOC doc crate). Do NOT split its timelines (4–8+ person-weeks, high regression risk) — revisit only if the bridge proves insufficient. **[Verified structure; judgment on effort]**

5. **Its weaknesses are real but bounded.** 22 CI-tracked known-failing kernel edge-case tests (none block the common workflow; all documented with issues); a 2-month-old, extremely fast-moving agent-driven codebase (pin your fork, cherry-pick deliberately — don't track daily); drawings/sheet-metal early; egui-based Rust UI (customizable by design — ui-kit draws from plain data, theme is tokenized); brand license covers name/logo/icon artwork (fine for a personal fork; replace artwork if you rebrand publicly). Code is MIT OR Apache-2.0. **[Verified]**

## Effort estimates (±50%)

| Strategy | Time to Onshape-style personal CAD | Verdict |
|---|---|---|
| A. Continue ForgeCAD | 6+ months, with severe kernel dead-end risk (OCCT-wasm blocked on-host) | **Reject** |
| B. Fork SolidCraft, keep/customize UI | **~4–8 person-weeks** (workspace mapping 1–2w + UI customization 2–4w + browser validation) | **Recommended** |
| C. SolidCraft engine + custom React frontend | ~3–5 person-months (rebuild all UI; sketch canvas alone 4–8w) | Keep as future option; the command registry + CI-proven wasm engine make it possible later, never mandatory now |

## Biggest remaining risks

1. Kernel edge cases on *your* parts (22 tracked upstream; build a local regression corpus early — the §8.2 workflow script is the seed).
2. Fork divergence from a fast upstream (mitigate: pin + cherry-pick; keep your changes concentrated in UI/workspace layers).
3. File-format churn (v80 + pending migrations): your pin defines your format.
4. Assemblies/drawings below Onshape maturity (joints/motion are good; top-down skeleton/flex and full drawings are future work — acceptable for personal use).
5. Runtime wasm behavior on this arm64 host: the full web app **compiles** for `wasm32-unknown-unknown` here (verified, 14 m 06 s, 0 errors); a local browser smoke test (trunk release build + serve + render) remains the first action of milestone M1. CI proves x86 nightly wasm + browser smoke.

## First milestone (M1)

**Prove the browser path on this host:** build/serve `solidcraft-web` (wasm32-unknown-unknown, WebGPU or `?webgl`), open in a local browser, and rebuild the representative part **through the UI** (sketch → extrude → fillet → cut → pattern → edit dimension → recompute). Only then start M2 (workspace/document mapping).

## What to carry over from ForgeCAD (deliberately)

- `crates/forge-doc` document-model shape → design reference for the workspace/Part-Studio mapping.
- `web/src` (React/Three.js viewport, SolidWorks-like controls, WASM bridge, Playwright harness) → parked seed for a future Option C frontend.
- Governance: handoff files, ADRs, phase protocol, honest KNOWN_LIMITATIONS tracking → re-initialize for the fork.
- **Do not port ForgeCAD code** (truck adapter, forge-sketch, forge-features): SolidCraft's equivalents are strictly stronger; porting imports the kernel ceiling you are escaping.

## Key evidence pointers

- Workflow verification artifacts: `/tmp/opencode/wf/` (scripts, results JSON, STEP/STL files, exported designs).
- SolidCraft honesty gate: `tests/KNOWN_FAILING_TESTS` (22), `docs/oracle.md` (90/90), `solidcore/AGENTS.md` ("the switch came with bugs").
- ForgeCAD kernel ceiling: `KNOWN_LIMITATIONS.md` KL-005/006/007, `docs/decisions/ADR-0003`.
- SolidCraft history incl. its own truck phase: commit `a97af44979` (2026-10-07) → `5508487156` (solidcore vendor-in).
- License boundary: `LICENSE-BRAND` vs `LICENSE-MIT`/`LICENSE-APACHE`, `solidcore/ATTRIBUTION.md` (NVIDIA SMLib, Apache-2.0).