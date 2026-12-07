# ENGINEERING_STANDARDS.md — ForgeCAD Engineering Standards

Binding standards for all code and process in this repository. Deviations
require a note in the relevant phase doc and handoff.

---

## 1. Language & Toolchain

- **Rust** (stable, pinned via `rust-toolchain.toml` once Phase 0 creates the
  workspace) for all computation: geometry, solving, features, documents.
- **TypeScript** (strict mode) + React for the browser UI.
- WASM target: `wasm32-unknown-unknown`. JS↔Rust boundary via `wasm-bindgen`
  (final choice confirmed in Phase 0).

## 2. Rust Standards

- `rustfmt` for formatting; `clippy` with `-D warnings` must pass.
- **No `unwrap()` / `expect()` in library code paths** that can receive user
  input or kernel results. Use `Result` with descriptive error types.
  (`unwrap` is acceptable in tests and truly unreachable invariants, with a
  comment justifying unreachability.)
- Error handling: typed errors per crate (`thiserror`); boundaries translate
  to JS-friendly error objects. Geometry/kernel errors **must propagate** —
  never swallow, never substitute fallback geometry.
- Public APIs documented with doc comments; `cargo doc` must build clean.
- No `unsafe` without an ADR and a safety comment.
- Determinism: no dependence on hash-order iteration, time, or randomness in
  geometry/document logic without explicit seeding/control.

## 3. TypeScript Standards

- `strict: true`; no `any` unless justified in a comment with a tracking note.
- ESLint + Prettier enforced from Phase 1 (config committed with the web app).
- UI is a thin layer: no geometry math in TypeScript. Coordinates/parameters
  cross the boundary as plain numbers/arrays with documented units (mm,
  degrees — see §5).

## 4. Process Standards

- Small, focused commits with imperative messages (≤72-char subject).
- One logical change per commit; docs updated in the same commit as the
  behavior they describe.
- `git status` / `git diff` reviewed before every commit.
- No force-push, no history rewriting, no destructive operations without
  explicit user authorization (AGENTS.md §4).
- Phase completion follows `docs/development/SESSION_PROTOCOL.md`.

## 5. Units & Conventions

- **Lengths: millimeters. Angles: degrees** at all API and document
  boundaries. Internal math may use radians only behind documented
  conversions.
- Tolerances: linear deflection for tessellation defaults decided in
  Phase 0/1 and documented in `docs/architecture/PERFORMANCE.md`.
- IDs: stable string UUIDs for documents, Part Studios, bodies, features,
  sketches, and sketch entities. IDs never reused or renumbered.

## 6. Dependency Policy

- Minimize dependencies, especially in the WASM path — binary size is a
  first-class constraint (budgets in `docs/architecture/PERFORMANCE.md`).
- Every new dependency recorded in the phase doc + CHANGELOG with
  justification. Kernel choice is governed by an ADR.
- License compatibility checked before adoption (project license TBD by
  Phase 8; prefer permissive).

## 7. Documentation Standards

- Every significant architectural change updates `ARCHITECTURE.md`, the
  relevant `docs/architecture/*.md`, and `CHANGELOG.md` in the same session.
- Decisions that constrain the future get an ADR (`docs/decisions/`).
- Handoffs follow the template in `docs/development/SESSION_PROTOCOL.md`.

## 8. Security & Robustness (applies from Phase 1)

- All persisted data validated on load (version, structure, ranges).
- Malformed input must produce errors, never panics (kernel fuzzing begins
  in Phase 8, but no known panicking paths may ship earlier).
- No secrets, tokens, or personal data anywhere in the repository.