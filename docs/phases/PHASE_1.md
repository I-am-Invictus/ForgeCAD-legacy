# PHASE_1.md — Application Foundation

- **Status:** NOT STARTED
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

- [ ] Crate layout per ARCHITECTURE.md §2; native tests green.
- [ ] Document model + invariants (ownership, ID stability) implemented.
- [ ] Persistence format + version field + round-trip tests.
- [ ] Seed features create/own bodies through the history.
- [ ] WASM command API + mesh export.
- [ ] Web app: document open/new, Part Studio list, feature tree panel
      (minimal), viewport with orbit/pan/zoom + selection.
- [ ] Save/load flow end-to-end in browser.
- [ ] Docs updated (ARCHITECTURE current state, DEVELOPMENT_SETUP commands,
      TESTING commands, CHANGELOG, KNOWN_LIMITATIONS).

## 4. Acceptance Criteria

| # | Criterion | Verification | Result |
|---|---|---|---|
| AC-1.1 | Document with ≥2 Part Studios, each with ≥2 independent bodies, can be created and displayed | browser walkthrough + unit tests | NOT TESTED |
| AC-1.2 | Feature tree shows the ordered history per Part Studio; seed features listed | browser walkthrough + unit tests | NOT TESTED |
| AC-1.3 | Viewport: orbit/pan/zoom works; selecting a body highlights it | browser walkthrough (recorded) | NOT TESTED |
| AC-1.4 | Save → reload round-trip preserves document semantics (bodies, history, IDs) | automated round-trip tests + manual browser check | NOT TESTED |
| AC-1.5 | Format version present; loading a mismatched/unknown version fails with a clear error | automated negative test | NOT TESTED |
| AC-1.6 | All crates test headlessly natively; WASM builds | recorded command output in handoff | NOT TESTED |
| AC-1.7 | Performance baselines recorded (load time, 10k-tri FPS) vs. PERFORMANCE.md budgets | measurement notes in handoff | NOT TESTED |
| AC-1.8 | Bodies are truly independent (no implicit cross-references; deleting one leaves others intact) | unit tests | NOT TESTED |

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

- Date: — · Session handoff: — · Commit: —