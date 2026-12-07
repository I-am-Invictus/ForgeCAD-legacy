# PROJECT_STATUS.md

> **Single source of truth for "where are we right now".**
> Updated at the end of every session. Read this first in every session.

---

## Current State

| Field | Value |
|---|---|
| Current phase | **Phase 0 — COMPLETE** |
| Phase status | COMPLETE (all 10 acceptance criteria PASS, 2026-12-07) |
| Application code | Rust workspace (5 crates) + `web/` demo page + WASM bridge |
| Blockers | None |
| Next action | **Begin a fresh session and execute Phase 1** (Application Foundation) |
| Latest handoff | `sessions/SESSION_2026-12-07_PHASE-0.md` |

## Environment Notes (verified 2026-12-07, Phase 0)

- Git: branch `main`, remote `origin/main`.
- Node.js v18.19.1 (too old for current Playwright; Phase 1 E2E needs a
  Node 20+ upgrade or the WebDriver path documented in the handoff).
- Rust: rustc/cargo **1.100.1** (`~/.cargo/bin`), targets installed:
  `aarch64-unknown-linux-gnu`, `wasm32-unknown-unknown`, `wasm32-wasip1`,
  `wasm32-wasip1-threads`; components `clippy`, `rustfmt`.
- wasm-bindgen-cli **0.2.130** installed (matches the crate dependency).
- Headless browser verification: Firefox **161.0** tarball
  (`/tmp/opencode/firefox`) + geckodriver **0.37.1** + **Xvfb** (WebGL only
  works under Xvfb; plain `--headless` exhausts GL drivers). See handoff §
  "Browser verification".
- Geometry kernel: **truck** (ADR-0003). OCCT/cadrum has no working
  `wasm32-unknown-unknown` path on this arm64 host (chains in ADR-0003).

## Phase History

| Phase | Name | Status | Completed |
|---|---|---|---|
| — | Bootstrap (documentation foundation) | COMPLETE | 2026-12-07 |
| 0 | Technical Foundation | COMPLETE | 2026-12-07 |
| 1 | Application Foundation | NOT STARTED | — |
| 2 | Parametric Sketching | NOT STARTED | — |
| 3 | Core Feature Modeling | NOT STARTED | — |
| 4 | Multi-Body Modeling | NOT STARTED | — |
| 5 | Advanced Features | NOT STARTED | — |
| 6 | Parametric History | NOT STARTED | — |
| 7 | Professional Interface | NOT STARTED | — |
| 8 | Engineering and Release | NOT STARTED | — |

## Immediate Next Actions (for the Phase 1 session)

1. Read `docs/phases/PHASE_1.md` and the Phase 0 handoff.
2. Execute Phase 1 exactly as specified; the Phase 0 demo (`web/index.html`,
   `crates/forge-wasm`) is the reference for the WASM boundary style.
3. Follow the Phase Completion Protocol in
   `docs/development/SESSION_PROTOCOL.md`, then stop.

---

*Last updated: 2026-12-07 (Phase 0 session).*