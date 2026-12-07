# DOCUMENT_MODEL.md — Document Model & Persistence

## 1. Object Hierarchy

```text
Document (persistence root, versioned)
 └── PartStudio[]            (independent modeling environments)
      ├── Body[]             (independent solids; no implicit cross-refs)
      ├── Sketch[]           (2D geometry + constraints; Phase 2)
      └── Feature[]          (ONE shared ordered history per Part Studio)
```

Invariants:
- A Body belongs to exactly one Part Studio.
- A Feature belongs to exactly one Part Studio and references other objects
  by **stable ID** (never by index or pointer).
- Part Studios are independent: no cross-Part-Studio references in Phases
  0–8 (assemblies out of scope).
- IDs are UUID strings, generated once, never reused.

## 2. Feature History Semantics

- Each Part Studio has one ordered list of features.
- A feature is `{ id, kind, parameters, inputs (ids), outputs (ids),
  status }`.
- Evaluation order = list order, subject to the dependency graph built in
  Phase 6 (order remains the user-visible truth).
- Feature `status`: `UpToDate | RecomputeNeeded | Errored(msg)`.

## 3. Persistence Format (defined in Phase 1)

Requirements:
- **Versioned**: top-level `format_version` (integer) + `app_version`.
- Human-debuggable envelope (JSON) is preferred; geometry payload encoding
  (JSON vs. base64/binary blob) is a Phase 1 decision recorded as an ADR if
  non-obvious.
- **Forward-compatible loading policy**: loader accepts `format_version <=
  supported`; newer versions are rejected with a clear error; migrations are
  explicit functions registered per version step, never silent guesses.
- Save is atomic from the user's perspective (build new doc → validate →
  swap), so a failed save never corrupts the in-memory document.

## 4. Round-Trip Guarantee

For every persisted object: `load(save(x)) ≡ x` (semantic equality: same
topology-affecting data; transient caches like tessellations may differ).
This is an automated test requirement from Phase 1 onward (TESTING.md §2).

## 5. What Is NOT Persisted (early phases)

- Viewport camera state (Phase 7 may add per-document view state).
- UI layout, recent files.
- Undo history (undo/redo is in-memory only, Phase 6).

## 6. Open Decisions (Phase 1)

- Geometry payload encoding (see §3).
- File extension + MIME type (`.forgecad`? `.fcad`?) — decide in Phase 1,
  record here.
- Whether documents embed kernel-version metadata (recommended: yes).