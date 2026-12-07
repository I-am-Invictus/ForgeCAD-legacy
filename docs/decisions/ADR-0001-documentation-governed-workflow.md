# ADR-0001 — Documentation-Governed Multi-Session Workflow

- **Status:** Accepted
- **Date:** 2026-12-07
- **Deciders:** project bootstrap session

## Context

ForgeCAD is developed across many independent AI sessions with limited
context windows. Sessions lose access to prior conversation history; a future
session may have no memory of previous decisions, debugging, or state. The
repository must therefore carry all project truth.

## Decision

1. The repository (not conversation history) is the source of truth.
2. `AGENTS.md` is the supreme engineering authority; `PROJECT_STATUS.md` is
   the live state; phase docs define requirements; ADRs record binding
   decisions.
3. One development phase is implemented per session, in strict order; each
   phase ends with the Phase Completion Protocol
   (`docs/development/SESSION_PROTOCOL.md`) and a session handoff in
   `sessions/`.
4. Every session begins with the standardized startup reading order
   (AGENTS.md §6) and ends with an updated handoff.
5. Context-budget rules (60–70% assessment, 80% safe-handoff priority) are
   binding (AGENTS.md §7).

## Consequences

- Positive: any session can resume without prior context; decisions are
  auditable; phase completion is verifiable, not claimed.
- Negative: documentation overhead every session; discipline required to
  keep docs truthful (mitigated by "code wins over docs" rule + handoff
  verification steps).

## Alternatives Considered

- Relying on long conversations / summarized memory — rejected: context
  windows are limited and compaction loses fidelity.
- Single mega-session development — rejected: violates the project's
  multi-phase structure and context limits.