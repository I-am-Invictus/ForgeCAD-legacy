# PHASE_1.md — Application Foundation

- **Status:** COMPLETE (2026-12-07, commit `d078d42c2f3a40083a535a96de3d61f89892ca74`)
- **Dependencies:** Phase 0 COMPLETE (kernel chosen, WASM pipeline proven)

## 1. Objective

Turn the Phase 0 spike into a minimal but real CAD application workflow:
create a document, add Part Studios, create independent solid bodies through
a feature tree, view them in a browser viewport, and persist/reload the
document.

## 2. Scope

### 2.1 Workspace & crates (per ARCHITECTURE.md §2)
- Establish `forge-kernel` facade crate, `forge-doc`, `forge-wasm` (others
  as needed). `web/` app scaffold (React + TS strict + Three.js).
- Build tooling for dev server + production build (finalized here; recorded
  in DEVELOPMENT_SETUP.md and TESTING.md).

### 2.2 Document model (forge-doc)
- Document / PartStudio / Body / Feature types per
  `docs/architecture/DOCUMENT_MODEL.md`; stable UUID IDs; one ordered
  feature history per Part Studio.
- Versioned persistence: `format_version`, save/load, round-trip equality,
  migration policy hooks (no migrations needed yet — the mechanism exists).
- File format decision (payload encoding, extension) recorded as ADR if
  non-obvious (DOCUMENT_MODEL.md §6).

### 2.3 Seed features
- Minimal history-entry primitives (box, cylinder) creating bodies —
  enough to prove the history pipeline without Phase 3 feature work.

### 2.4 WASM bridge & viewport
- Command API across wasm-bindgen: create doc, add Part Studio, add seed
  feature, request meshes.
- Three.js viewport: orbit/pan/zoom (middle-mouse + modifiers), body
  selection highlight, edge rendering for CAD look.
- Mesh pipeline: kernel tessellation → typed arrays → Three.js.

### 2.5 Persistence UX (minimal)
- Save/load a document file (browser File System Access API where
  available, download/upload fallback — decide and document).
- Load errors surfaced honestly (version mismatch → clear message).

## 3. Implementation Tasks (checklist)

- [x] Crate layout per ARCHITECTURE.md §2; native tests green.
      (`forge-doc`, `forge-features` added; 51 native tests pass.)
- [x] Document model + invariants (ownership, ID stability) implemented.
      (`crates/forge-doc`; `validate()` + invariant tests.)
- [x] Persistence format + version field + round-trip tests.
      (ADR-0004; `persistence.rs` + negative/migration tests.)
- [x] Seed features create/own bodies through the history.
      (`crates/forge-features` evaluate; box/cylinder.)
- [x] WASM command API + mesh export.
      (`forge-wasm` `Engine`; `body_mesh`/`body_edges`.)
- [x] Web app: document open/new, Part Studio list, feature tree panel
      (minimal), viewport with orbit/pan/zoom + selection.
      (`web/src/App.tsx`, `Sidebar.tsx`, `Toolbar.tsx`, `viewport/`.)
- [x] Save/load flow end-to-end in browser.
      (`web/src/persistence.ts`; E2E AC-1.4.)
- [x] Docs updated (ARCHITECTURE current state, DEVELOPMENT_SETUP commands,
      TESTING commands, CHANGELOG, KNOWN_LIMITATIONS).
      (Completed by the 2026-12-07 reconciliation session — the Phase 1
      session committed code without these updates.)

## 4. Acceptance Criteria

Evaluated 2026-12-07. Full evidence: `sessions/SESSION_2026-12-07_PHASE-1.md`
§4 (re-verification run at commit `d078d42`; Phase 1-session-reported
figures labeled as such).

| # | Criterion | Verification | Result |
|---|---|---|---|
| AC-1.1 | Document with ≥2 Part Studios, each with ≥2 independent bodies, can be created and displayed | browser walkthrough + unit tests | PASS (E2E `AC-1.1 …` + native `part_studios_are_independent` et al.) |
| AC-1.2 | Feature tree shows the ordered history per Part Studio; seed features listed | browser walkthrough + unit tests | PASS (E2E `AC-1.2 …`; DOM order == engine history order) |
| AC-1.3 | Viewport: orbit/pan/zoom works; selecting a body highlights it | browser walkthrough (recorded) | PASS (E2E `AC-1.3 …`; camera-state + selection assertions; modifier-binding fix, handoff §3.1) |
| AC-1.4 | Save → reload round-trip preserves document semantics (bodies, history, IDs) | automated round-trip tests + manual browser check | PASS (E2E `AC-1.4 …` deep-equality after reload; native round-trip tests) |
| AC-1.5 | Format version present; loading a mismatched/unknown version fails with a clear error | automated negative test | PASS (E2E `AC-1.5 …` `version_too_new`/`malformed` banners; native negative + migration tests) |
| AC-1.6 | All crates test headlessly natively; WASM builds | recorded command output in handoff | PASS (`cargo test --workspace` 51/51; `scripts/build-wasm.sh` 478,953 B gzipped) |
| AC-1.7 | Performance baselines recorded (load time, 10k-tri FPS) vs. PERFORMANCE.md budgets | measurement notes in handoff | PASS (handoff §4.1/§4.3; 41.7 FPS reported by Phase 1 session, 52.66 FPS re-verified — both SwiftShader software rendering; load→interactive 183 ms; save/load 7 ms) |
| AC-1.8 | Bodies are truly independent (no implicit cross-references; deleting one leaves others intact) | unit tests | PASS (E2E `AC-1.8 …`; native `bodies_have_no_cross_references`, `deleting_one_body_leaves_unrelated_bodies_intact`) |

## 5. Testing Requirements

- Unit: document model invariants, ID stability, history ordering.
- Integration: save/load round-trip (incl. negative version tests).
- Browser: scripted or documented-step verification of AC-1.1/1.3/1.4.
- E2E framework decision recorded (Playwright planned) even if first E2E
  tests land in Phase 2.

## 6. Out of Scope

- Sketching, constraints, extrude/cut/revolve features (Phase 2–3).
- Undo/redo, multi-file management, cloud.
- Assembly-like cross-document references (out of scope entirely).

## 7. Completion Record

- Date: 2026-12-07
- Session handoff: `sessions/SESSION_2026-12-07_PHASE-1.md` (authored by
  the same-day documentation reconciliation session; the Phase 1 session
  did not commit a handoff — see the handoff's provenance note)
- Commit: `d078d42c2f3a40083a535a96de3d61f89892ca74`
- Acceptance criteria: 8/8 PASS (evidence in the handoff §4.4)