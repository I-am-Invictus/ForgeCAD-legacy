# PROJECT_STATUS.md

> **Single source of truth for "where are we right now".**
> Updated at the end of every session. Read this first in every session.

---

## Current State

| Field | Value |
|---|---|
| Current phase | **None — bootstrap complete, Phase 0 not started** |
| Phase status | NOT STARTED |
| Application code | None (documentation-only repository so far) |
| Blockers | None |
| Next action | **Begin a fresh session and execute Phase 0** using the prompt in `docs/development/SESSION_PROTOCOL.md` |
| Latest handoff | `sessions/SESSION_2026-12-07_PHASE-0-PRE.md` |

## Environment Notes (verified 2026-12-07)

- Git: initialized, branch `main`, remote `origin/main` configured.
- Node.js v18.19.1 available.
- **Rust toolchain NOT installed** on this machine — installing `rustup`,
  the stable toolchain, and `wasm32-unknown-unknown` target is a Phase 0 task.

## Phase History

| Phase | Name | Status | Completed |
|---|---|---|---|
| — | Bootstrap (documentation foundation) | COMPLETE | 2026-12-07 |
| 0 | Technical Foundation | NOT STARTED | — |
| 1 | Application Foundation | NOT STARTED | — |
| 2 | Parametric Sketching | NOT STARTED | — |
| 3 | Core Feature Modeling | NOT STARTED | — |
| 4 | Multi-Body Modeling | NOT STARTED | — |
| 5 | Advanced Features | NOT STARTED | — |
| 6 | Parametric History | NOT STARTED | — |
| 7 | Professional Interface | NOT STARTED | — |
| 8 | Engineering and Release | NOT STARTED | — |

## Immediate Next Actions (for the Phase 0 session)

1. Install Rust toolchain + `wasm32-unknown-unknown` target (see
   `docs/development/DEVELOPMENT_SETUP.md`).
2. Execute `docs/phases/PHASE_0.md` exactly as specified.
3. Record the geometry-kernel decision as an ADR in `docs/decisions/`.
4. Follow the Phase Completion Protocol in
   `docs/development/SESSION_PROTOCOL.md`, then stop.

---

*Last updated: 2026-12-07 (bootstrap session).*