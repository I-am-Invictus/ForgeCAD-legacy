# PHASE_7.md — Professional Interface

- **Status:** NOT STARTED
- **Dependencies:** Phase 6 COMPLETE

## 1. Objective

Onshape-style document interface with SolidWorks-style viewport controls,
customizable shortcuts, resizable panels, tooltips, and a professional
visual design pass — without changing engine behavior.

## 2. Scope

### 2.1 Interface layout (Onshape-style)
- Document tabs / Part Studio tabs; feature tree panel with expand/collapse,
  drag-free ordering display, status icons (up-to-date / errored /
  suppressed / rolled-back).
- Toolbars: sketch, features, operate groups; contextual activation
  (e.g., sketch tools only active in sketch mode).
- Panel system: resizable (drag handles), collapsible, layout persisted
  per user (local storage).

### 2.2 Viewport controls (SolidWorks-style)
- Middle-mouse drag = orbit; shift+middle = pan; scroll = zoom;
  standard-model shortcuts configurable.
- Selection: click face/edge/body; selection filters + highlight styles
  (CAD-appropriate: edges visible, faces shaded).
- View orientation cube or compass (simple is fine); standard views
  (front/top/right/iso) + fit-to-selection.

### 2.3 Customizable shortcuts
- Keymap editor UI + persisted custom keymaps; defaults documented.

### 2.4 Tooltips & discoverability
- Tooltips on all toolbar actions; status-bar hints for active tool/state;
  first-run guidance minimal but present.

### 2.5 Visual design pass
- Consistent design tokens (color, spacing, typography), dark/light or
  single professional theme (decide + record), iconography, loading/empty/
  error states polished.

### 2.6 Interaction correctness
- All Phases 1–6 workflows reachable and usable via the new UI with no
  regressions in engine behavior.

## 3. Implementation Tasks (checklist)

- [ ] Layout + tab system + feature tree UX.
- [ ] Toolbar system with contextual activation.
- [ ] Viewport control scheme (middle-mouse orbit etc.) + standard views.
- [ ] Selection UX (face/edge/body) + highlight styles.
- [ ] Resizable/collapsible panels + persisted layout.
- [ ] Shortcut system + keymap editor + persistence.
- [ ] Tooltips + status hints.
- [ ] Visual design pass (tokens, states, icons).
- [ ] E2E tests for core workflows through the new UI.
- [ ] Docs updated (UI/UX notes in ARCHITECTURE, CHANGELOG).

## 4. Acceptance Criteria

| # | Criterion | Verification | Result |
|---|---|---|---|
| AC-7.1 | Full workflow demo (new doc → Part Studio → sketch → extrude/cut → fillet → rollback → undo) completable entirely via UI | recorded E2E/manual walkthrough | NOT TESTED |
| AC-7.2 | SolidWorks-style viewport controls functional (middle-mouse orbit, pan, zoom, standard views) | browser verification | NOT TESTED |
| AC-7.3 | Feature tree shows status (up-to-date/errored/suppressed/rollback) accurately | tests + walkthrough | NOT TESTED |
| AC-7.4 | Panels resize/collapse; layout persists across reloads | browser verification | NOT TESTED |
| AC-7.5 | Shortcuts customizable; custom keymap persists and applies | tests + browser verification | NOT TESTED |
| AC-7.6 | Tooltips present on all toolbar actions; no dead-end UI states (every error state has a visible message) | walkthrough checklist | NOT TESTED |
| AC-7.7 | No engine regressions: full native test suite green | recorded output | NOT TESTED |
| AC-7.8 | Viewport remains ≥30 FPS on 10k-triangle scene after UI changes | measurement recorded | NOT TESTED |

## 5. Testing Requirements

- E2E tests for the AC-7.1 workflow (framework from Phase 1 decision).
- UI state tests where cheap (tree status rendering, keymap persistence).
- Performance re-measurement (AC-7.8).

## 6. Out of Scope

- New modeling capabilities (this phase is interface-only; engine changes
  limited to UI-support plumbing).
- Collaboration UI, mobile/touch layouts, localization.

## 7. Completion Record

- Date: — · Session handoff: — · Commit: —