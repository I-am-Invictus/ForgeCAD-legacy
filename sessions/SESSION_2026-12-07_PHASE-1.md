# SESSION_2026-12-07_PHASE-1.md — Phase 1: Application Foundation

> **Provenance note.** The Phase 1 session committed the implementation as
> `d078d42c2f3a40083a535a96de3d61f89892ca74` ("Phase 1 Completed") but did
> **not** commit a session handoff and did not update the project
> documentation. This handoff was authored by a later documentation
> reconciliation session on the same day. It reconstructs the Phase 1 record
> from four sources: (a) the commit itself, (b) the Phase 1 spec
> (`docs/phases/PHASE_1.md`), (c) the ADRs committed with the phase
> (ADR-0004, ADR-0005), and (d) a **fresh re-verification run executed
> against the committed state** during the reconciliation session.
> Results are labeled **[re-verified]** (this session's commands, output
> recorded below) or **[reported by Phase 1 session]** (facts carried by
> the reconciliation instructions whose raw output was not committed and
> cannot be independently recovered). Nothing is claimed as verified that
> was not actually observed.

## 1. Session identification

| Field | Value |
|---|---|
| Date | 2026-12-07 |
| Phase | Phase 1 — Application Foundation |
| Session number | Phase 1 was session 3 (bootstrap `…PHASE-0-PRE.md` = 1, Phase 0 = 2). This handoff was authored in session 4 (documentation reconciliation, same day). |
| Branch | `main` |
| Base commit | `7ee1eeb` (Phase 0 handoff) |
| Phase commit | `d078d42c2f3a40083a535a96de3d61f89892ca74` |
| Handoff | this file (created during reconciliation; **not** committed by the Phase 1 session) |
| Objective | Execute Phase 1 end to end: document model, versioned persistence, seed features through a shared history, WASM command API, Three.js viewport with orbit/pan/zoom + selection, browser save/load, E2E verification, performance baselines |

## 2. Work completed (as committed in `d078d42`)

### 2.1 `forge-doc` — document model + versioned persistence (new crate)
- `Document` → `PartStudio` (multiple) → `Body` (multiple, independent) +
  one ordered `Feature` history per Part Studio, per
  `docs/architecture/DOCUMENT_MODEL.md`. Stable UUID-style IDs
  (`src/id.rs`, serialize as plain strings), auto-naming per kind.
- Reference geometry / reference planes present in the model
  (`src/document.rs` `ReferenceGeometry`, `ReferencePlane`) for Phase 2.
- Invariants enforced by `validate()`: no orphan bodies, no dangling
  feature outputs, ownership consistency, parameter sanity — structured
  `DocError{kind, context}` (`src/error.rs`).
- Persistence per **ADR-0004**: versioned JSON envelope
  (`format_version`, `app_version`, `kernel.name`, `document`), `.fcad`
  extension, geometry **derived from feature history** (never stored).
  Migration registry + `migrate()` chain ships even though version 1 has
  no migrations. Loader refuses newer versions
  (`version_too_new`), unmigrated older versions (`version_unsupported`),
  malformed trees (`malformed` / `invalid_document`) — atomic, never
  partially loaded.

### 2.2 `forge-features` — seed feature evaluation (new crate)
- `evaluate(document, kernel) -> Evaluation` maps every body to a kernel
  solid handle by re-evaluating the ordered history (box/cylinder seed
  features); `FeatureError` distinguishes document errors from
  evaluation failures with feature id/name context.

### 2.3 `forge-kernel-truck` additions
- Cylinder primitive (`cylinder_volume_is_analytic` — exact analytic
  check), positioned box placement, `translate` (shape-preserving,
  non-finite rejection).
- Edge extraction with segment deduplication for CAD-style rendering
  (`box_edge_segments_are_deduplicated`,
  `cylinder_edge_segments_respect_samples`).
- Phase 0 Boolean degeneracy behavior unchanged (regression tests still
  pass; KL-005 stands).

### 2.4 `forge-wasm` — `Engine` JS API
- New `Engine` (distinct from the Phase 0 `WasmKernel`, which remains for
  the demo): `new_document`, `open_document`, `save_json`,
  `document_json`, `add_part_studio`, `delete_part_studio`,
  `add_box_feature`, `add_cylinder_feature`, `delete_body`,
  `delete_feature`, `body_mesh`, `body_edges`, `body_volume`, plus
  `format_version`/`app_version`/`kernel_name`.
- Errors cross the boundary as structured plain JS objects
  `{kind, context, message}` (see fix #2 below).

### 2.5 `web/` — browser application (React 19 + TypeScript strict + Vite 6 + Three.js 0.187)
- `src/App.tsx`: document new/open/save, Part Studio list, parts list,
  feature-tree panel, error banner.
- `src/viewport/Viewport.tsx` + `controls.ts`: Three.js viewport with
  SolidWorks-like bindings (middle = orbit, Shift+middle = pan,
  Ctrl+middle = zoom, wheel = zoom), body selection + highlight, edge
  rendering (see fix #1 below).
- `src/persistence.ts`: File System Access API where available,
  download/upload fallback (ADR-0004 decision 5).
- `src/test-hooks.ts`: `window.__forge` hook surface driving the same
  command paths as the UI (used by E2E).
- Phase 0 demo preserved at `web/phase0/`; `scripts/build-wasm.sh` now
  emits bindings to `web/public/pkg`.

### 2.6 E2E suite (ADR-0005)
- Playwright (`@playwright/test` 1.65) on **Node 20.18.1** installed at
  `~/.local/node20` (system Node 18 untouched), chromium **headless
  shell** with SwiftShader WebGL. geckodriver fallback documented, not
  adopted.
- `web/e2e/app.spec.ts`: 7 tests covering AC-1.1–1.5, AC-1.8 (browser
  side) and AC-1.7 (performance baselines, printed as `PERF_BASELINES`).
  Runs against the **production build** served by `vite preview`
  (`web/playwright.config.ts`).

### 2.7 Decisions
- **ADR-0004** — document persistence format (accepted, indexed).
- **ADR-0005** — E2E framework: Playwright on Node 20 (accepted,
  indexed).

## 3. Fixes discovered during Phase 1

All three are present and commented in the committed code:

1. **Modifier-specific viewport bindings must precede fallback
   bindings.** `matchAction` returns the *first* matching binding and a
   binding with no required modifiers matches any press of that button, so
   the bare middle-button orbit fallback must come *after*
   Shift/Ctrl+middle bindings or Shift/Ctrl+middle drags get swallowed by
   plain orbit. Fixed ordering: `web/src/viewport/controls.ts:33-46`
   (`DEFAULT_BINDINGS`: Shift+middle=pan, Ctrl+middle=zoom, then bare
   middle=orbit, right=pan).
2. **`serde_wasm_bindgen` structured errors must serialize into
   JS-compatible plain objects.** Default serialization turns maps into ES
   `Map`s, so UI code cannot branch on `err.kind`. Fixed by using
   `Serializer::json_compatible()` in `error_js()`:
   `crates/forge-wasm/src/lib.rs:44-62`.
3. **Playwright test mutations require a React commit/settle step before
   dependent commands.** Hook commands read committed React state;
   back-to-back `page.evaluate` calls race React's commits. Fixed by the
   `settle()` helper (three `requestAnimationFrame` frames span commit +
   paint + effect flush) and routing every mutation through the `fx`
   wrappers: `web/e2e/app.spec.ts:35-80`.

## 4. Verification

### 4.1 Re-verified during reconciliation (2026-12-07, at commit `d078d42`, clean tree)

Exact commands and results:

```text
cargo fmt --all -- --check                                  → clean
cargo clippy --workspace --all-targets -- -D warnings       → clean
  (future-incompat notes only for transitive nom 3.2.1 / quick-xml 0.22.0,
   same as Phase 0 — not actionable)
cargo test --workspace                                      → 51 passed, 0 failed
  forge-demo tests/demo.rs            6 passed
  forge-doc unit tests               17 passed
  forge-doc tests/invariants.rs       9 passed
  forge-doc tests/persistence.rs      5 passed
  forge-features unit tests           4 passed
  forge-kernel-truck unit tests      10 passed
cargo run -p forge-demo --release                           → ALL CHECKS PASSED
  box 2x3x4 V=24 A=52 faces=6 edges=24; extrude 4x3x5 V=60 A=94;
  union 1875; difference 875; intersection 125; tessellate 12 tris;
  5 structured errors ([invalid_input] …)
scripts/build-wasm.sh                                       → web/public/pkg/forge_wasm_bg.wasm
  1,430,099 B raw / 478,953 B gzipped (budget ≤ 15 MB — PASS;
  grew from Phase 0's 260,825 B: document model + feature engine + edges)
npm run typecheck   (web/, Node 20.18.1 via ~/.local/node20) → clean
npm run lint        (web/)                                    → clean
npm run build       (web/)                                    → OK
  dist/assets/index-*.js 772.97 kB (gzip 207.63 kB); vite chunk-size
  warning (>500 kB) — cosmetic, not fixed
npx prettier --check .  (web/)                                → 3 pre-existing
  style warnings (tsconfig.json, tsconfig.node.json, tsconfig.e2e.json);
  cosmetic, present in the commit, not fixed (docs-only session)
npx playwright test (web/, Node 20.18.1, vite preview)        → 7 passed (19.1 s)
  ✓ AC-1.1 two Part Studios with two bodies each are created and displayed
  ✓ AC-1.2 feature tree displays ordered history and switches per Part Studio
  ✓ AC-1.3 orbit/pan/zoom and body selection work in the viewport
  ✓ AC-1.4 save and reload in the browser preserve document semantics
  ✓ AC-1.5 unsupported format version fails with a clear structured error
  ✓ AC-1.8 deleting one body leaves unrelated bodies intact
  ✓ AC-1.7 performance baselines are measured and recorded

PERF_BASELINES (re-verification run, production build, SwiftShader):
  startupMs 158.7 · firstRenderMs 24.3 · navigationToNowMs 463.6
  newDocMs 0.4 · openMs 7 (save/load round-trip)
  meshBench 0.4 ms / 12 triangles / 720 B
  sceneTriangles 14,304 (1 cylinder at default deflection)
  fpsOrbiting10k 52.66
  renderer: "ANGLE (Google, Vulkan 1.3.0 (SwiftShader Device (LLVM 10.0.0)
    (0x0000C0DE)), SwiftShader driver)" — software rendering (ADR-0005)
```

### 4.2 Reported by the Phase 1 session — raw output not committed, not independently verifiable

- **41.7 FPS** orbiting the ≥10k-triangle scene under SwiftShader. This
  figure was carried by the reconciliation instructions as the Phase 1
  session's measurement; the original `PERF_BASELINES` output was not
  committed. The reconciliation re-run measured **52.66 FPS** on the same
  SwiftShader backend (§4.1). Both values satisfy the ≥30 FPS budget; the
  SwiftShader qualification applies to both (software rendering,
  not representative of GPU hardware — ADR-0005).
- Final Playwright run of the Phase 1 session passed:
  `web/test-results/.last-run.json` = `{"status": "passed",
  "failedTests": []}` (file timestamped 2026-12-07 12:06, before the
  12:49 commit). Screenshot artifacts `ac11-two-studios.png` and
  `ac13-viewport.png` exist under `web/test-results/` (gitignored,
  machine-local).
- The Phase 1 session's cargo/npm gate outputs were not committed; the
  §4.1 re-run supersedes them.

### 4.3 Performance budget evaluation (PERFORMANCE.md)

| Budget | Measured (re-verified) | Result |
|---|---|---|
| WASM engine ≤ 15 MB gzipped | 478,953 B | PASS |
| Engine load→interactive ≤ 3 s | startup 158.7 ms + first render 24.3 ms | PASS |
| Viewport 10k-tri scene ≥ 30 FPS | 52.66 FPS re-verified / 41.7 FPS reported — **SwiftShader (software rendering)** | PASS |
| Save/load round-trip ≤ 1 s | openMs 7 ms | PASS |

### 4.4 Acceptance criteria evaluation (PHASE_1.md §4)

| # | Criterion | Result | Evidence |
|---|---|---|---|
| AC-1.1 | ≥2 Part Studios, each ≥2 independent bodies, created + displayed | **PASS** | E2E AC-1.1 (re-verified §4.1); native `document_contains_multiple_part_studios`, `part_studio_contains_multiple_bodies`, `part_studios_are_independent` |
| AC-1.2 | Feature tree shows ordered history per Part Studio | **PASS** | E2E AC-1.2 (DOM order == engine history order, per-studio switching); native `each_part_studio_has_its_own_history`, `history_order_is_deterministic` |
| AC-1.3 | Orbit/pan/zoom works; selecting a body highlights it | **PASS** | E2E AC-1.3 (camera-state assertions for orbit/pan/zoom, selection + deselect, parts-list highlight); fix #1 (binding order) |
| AC-1.4 | Save → reload round-trip preserves semantics | **PASS** | E2E AC-1.4 (deep-equality after page reload, incl. deletion persistence + geometry regeneration); native `round_trip_preserves_document_semantics`, `round_trip_after_body_deletion` |
| AC-1.5 | Version present; mismatched/unknown version fails clearly | **PASS** | E2E AC-1.5 (`version_too_new` banner with version number; malformed input → `malformed`); native `newer_version_is_rejected_with_structured_error`, `older_version_without_migration_is_rejected`, `missing_version_is_malformed`, `unsupported_newer_version_fails_clearly`, `format_version_is_present` |
| AC-1.6 | All crates test headlessly natively; WASM builds | **PASS** | `cargo test --workspace` 51/51; `scripts/build-wasm.sh` → 478,953 B gzipped (re-verified §4.1) |
| AC-1.7 | Performance baselines recorded vs. budgets | **PASS** | `PERF_BASELINES` recorded (§4.1 re-verified; 41.7 FPS reported by Phase 1 session, SwiftShader); all budgets PASS (§4.3) |
| AC-1.8 | Bodies truly independent; deleting one leaves others intact | **PASS** | E2E AC-1.8 (studio 2 byte-identical after deletion); native `bodies_have_no_cross_references`, `body::tests::body_carries_no_cross_references`, `deleting_one_body_leaves_unrelated_bodies_intact` |

All eight criteria PASS with recorded evidence. No criterion is marked PASS
without a test or measurement behind it.

## 5. Current implementation state

- Working: multi-Part-Studio documents with independent bodies; ordered
  per-Studio feature histories; box/cylinder seed features; versioned
  `.fcad` persistence with migration mechanism + honest version errors;
  React UI (studio list, parts list, feature tree, toolbar, error
  banner); Three.js viewport with SolidWorks-like controls, selection
  highlight, edge rendering; browser save/load (FS Access API +
  fallback); 7-test Playwright E2E suite on the production build.
- Not implemented (by design, later phases): sketches/constraints/solver
  (Phase 2), extrude/cut/revolve features (Phase 3), cross-body Booleans
  (Phase 4), undo/redo, professional UX polish.
- Known traps: coplanar/coincident Boolean operands still fail by design
  (KL-005); `web/public/pkg` must be regenerated via `scripts/build-wasm.sh`
  after any `forge-wasm` change before `npm run build`/E2E; web tooling
  requires `~/.local/node20/bin` first on PATH (ADR-0005); E2E mutations
  must always go through the `fx`/`settle` wrappers (fix #3).

## 6. Outstanding work / follow-ups

- **Phase 2 (next session):** `docs/phases/PHASE_2.md` — parametric
  sketching (`forge-sketch`): entities, constraints, solver with DOF
  reporting, sketch UI. Reference planes already exist in the document
  model (`forge-doc` `ReferencePlane`).
- Cosmetic debt (not blocking): prettier style warnings on the three
  `tsconfig*.json` files; vite chunk-size warning on the main bundle.
- Phase 5 kernel gate (ADR-0003) — unchanged, do not forget.
- truck transitive future-incompat warnings (`nom 3.2.1`, `quick-xml
  0.22.0`) — watch at dependency bumps.

## 7. Exact continuation instructions (Phase 2 session)

1. Read, in order: `AGENTS.md`, `PROJECT_STATUS.md`, `ROADMAP.md`
   (Phase 2 entry), `docs/phases/PHASE_2.md`, this handoff,
   `docs/decisions/ADR_INDEX.md` (ADR-0004/0005), then
   `git log --oneline -5` and `git status`.
2. Environment: `export PATH="$HOME/.cargo/bin:$HOME/.local/node20/bin:$PATH"`
   (cargo + Node 20 for web tasks). Run the native gates first:
   `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --
   -D warnings`, `cargo test --workspace` — expect clean + **51 passed**.
3. Rebuild the engine after any `forge-wasm`/`forge-doc`/`forge-kernel*`
   change: `./scripts/build-wasm.sh`, then `cd web && npm run build`
   before E2E (E2E runs against `vite preview` of `dist/`).
4. E2E baseline: `cd web && npx playwright test` — expect **7 passed**.
   Any new E2E test must use the `fx`/`settle` mutation wrappers
   (`web/e2e/app.spec.ts:35-80`) — fix #3.
5. Begin Phase 2 per its spec only. Do not start Phase 3 in the same
   session.
6. Close the session with the Phase Completion Protocol
   (`docs/development/SESSION_PROTOCOL.md`) and a committed handoff in
   `sessions/` — the Phase 1 session's missing handoff is the cautionary
   example; do not repeat it.

## 8. Git state

- Branch `main` at `d078d42c2f3a40083a535a96de3d61f89892ca74`; remote
  `origin/main` points at the same commit (pushed).
- The reconciliation session left documentation changes + this handoff
  **uncommitted** in the working tree (no commit without explicit
  authorization). No application code was modified.