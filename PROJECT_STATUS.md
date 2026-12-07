# PROJECT_STATUS.md

> **Single source of truth for "where are we right now".**
> Updated at the end of every session. Read this first in every session.

---

## Current State

| Field | Value |
|---|---|
| Phase | 2 |
| Status | IN PROGRESS |
| Phase status | Phase 2 in progress — **Rust side complete** (`forge-sketch` engine + `forge-doc`/`forge-features` integration; 116 workspace tests green, fmt/clippy clean). Remaining: WASM API, sketch UI, E2E, perf, phase docs |
| Phase commit | *(uncommitted — Phase 2 work in progress on top of `401a7c3`)* |
| Application code | Rust workspace (7 crates) + React/TS web app + WASM bridge + Playwright E2E |
| Blockers | None |
| Next Phase | 2 (continuing) |
| Next Action | **Continue Phase 2**: wire `forge-sketch` into `forge-wasm` (sketch commands), then the sketch UI, E2E, perf, docs. See the Phase 2 handoff for exact steps |
| Latest handoff | `sessions/SESSION_2026-12-07_PHASE-2.md` |

> Note: the Phase 1 handoff was authored by a documentation reconciliation
> session later the same day — the Phase 1 session committed the code but
> not its handoff or doc updates. The handoff records which results were
> re-verified and which were only reported by the Phase 1 session.

## Environment Notes (verified 2026-12-07, Phase 1)

- Git: branch `main`, remote `origin/main` (at `d078d42`).
- Node.js: system v18.19.1 (untouched); **Node v20.18.1 at
  `~/.local/node20`** for all web tooling (npm, vite, playwright) — put
  `~/.local/node20/bin` first on PATH (ADR-0005).
- Rust: rustc/cargo **1.100.1** (`~/.cargo/bin`), targets installed:
  `aarch64-unknown-linux-gnu`, `wasm32-unknown-unknown`, `wasm32-wasip1`,
  `wasm32-wasip1-threads`; components `clippy`, `rustfmt`.
- wasm-bindgen-cli **0.2.130** installed (matches the crate dependency).
- E2E: **Playwright** (`@playwright/test` 1.65) driving chromium headless
  shell with **SwiftShader** WebGL (software rendering — FPS numbers are
  software-rendering baselines, ADR-0005). geckodriver 0.37.1 + Firefox
  161 + Xvfb remains the documented fallback (Phase 0 handoff §2.5).
- Geometry kernel: **truck** (ADR-0003). OCCT/cadrum has no working
  `wasm32-unknown-unknown` path on this arm64 host (chains in ADR-0003).

## Phase History

| Phase | Name | Status | Completed |
|---|---|---|---|
| — | Bootstrap (documentation foundation) | COMPLETE | 2026-12-07 |
| 0 | Technical Foundation | COMPLETE | 2026-12-07 |
| 1 | Application Foundation | COMPLETE | 2026-12-07 |
| 2 | Parametric Sketching | IN PROGRESS | — |
| 3 | Core Feature Modeling | NOT STARTED | — |
| 4 | Multi-Body Modeling | NOT STARTED | — |
| 5 | Advanced Features | NOT STARTED | — |
| 6 | Parametric History | NOT STARTED | — |
| 7 | Professional Interface | NOT STARTED | — |
| 8 | Engineering and Release | NOT STARTED | — |

## Immediate Next Actions (continuing Phase 2)

The Rust side of Phase 2 is complete and green (see the Phase 2 handoff).
Remaining, in order:

1. Read `docs/phases/PHASE_2.md` (AC-2.1…AC-2.7) and the Phase 2 handoff
   (`sessions/SESSION_2026-12-07_PHASE-2.md`) — it has exact continuation steps.
2. Wire `forge-sketch` into `crates/forge-wasm` (sketch commands returning
   `{document, solve}` JSON), then build the sketch UI in `web/` (mode,
   tools, constraints, dimensions, DOF/state display, drag re-solve, snap).
3. E2E (Playwright), performance measurement (< 16 ms / ≤ 50 entities),
   phase docs, then follow the Phase Completion Protocol and stop.

---

*Last updated: 2026-12-07 (Phase 2 in progress — Rust side complete).*