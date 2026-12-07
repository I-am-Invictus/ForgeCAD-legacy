# CHANGELOG.md

All meaningful changes to ForgeCAD recorded chronologically.
Format loosely follows Keep a Changelog. Newest first.

## [Unreleased]

### 2026-12-07 — Bootstrap: project governance & documentation foundation

**Added**
- `AGENTS.md` — permanent engineering instructions (project identity,
  architectural principles, mandatory rules, phase/session discipline,
  context-management policy).
- `README.md`, `ROADMAP.md` (Phases 0–8 with dependencies),
  `PROJECT_STATUS.md`, `ARCHITECTURE.md` (target architecture),
  `ENGINEERING_STANDARDS.md`, `TESTING.md`, `KNOWN_LIMITATIONS.md`.
- `docs/architecture/` — SYSTEM_OVERVIEW, GEOMETRY_KERNEL, DOCUMENT_MODEL,
  FEATURE_ENGINE, SKETCH_SOLVER, PERFORMANCE.
- `docs/decisions/` — ADR index + ADR-0001 (documentation-governed
  multi-session workflow), ADR-0002 (geometry kernel selection deferred to
  Phase 0 evaluation).
- `docs/phases/PHASE_0.md` … `PHASE_8.md` — per-phase scope, tasks,
  acceptance criteria.
- `docs/development/SESSION_PROTOCOL.md` — session startup protocol,
  phase-completion protocol, reusable phase-start prompt.
- `docs/development/DEVELOPMENT_SETUP.md`, `docs/testing/TEST_STRATEGY.md`,
  `docs/handoffs/README.md`, `sessions/README.md`, `scripts/README.md`.
- Bootstrap session handoff `sessions/SESSION_2026-12-07_PHASE-0-PRE.md`.

**Decisions**
- Assemblies explicitly out of scope (AGENTS.md §3.8).
- One phase per session, strict phase ordering, PASS/FAIL/NOT TESTED
  acceptance evaluation.

**Changed**
- Nothing — no application code exists yet.

### Environment notes recorded at bootstrap
- Git repo initialized (branch `main`, remote `origin`).
- Node v18.19.1 present; Rust toolchain absent (Phase 0 task, KL-001).