# ADR_INDEX.md — Architecture Decision Records

ADRs record decisions that constrain future work. Format: short, numbered,
immutable once accepted (supersede with a new ADR instead of editing).

| # | Title | Status | Date |
|---|---|---|---|
| [ADR-0001](ADR-0001-documentation-governed-workflow.md) | Documentation-governed multi-session workflow | Accepted | 2026-12-07 |
| [ADR-0002](ADR-0002-defer-kernel-selection.md) | Geometry kernel selection deferred to Phase 0 evaluation | Accepted | 2026-12-07 |
| [ADR-0003](ADR-0003-geometry-kernel-truck.md) | Geometry kernel: truck for Phases 0–4, re-evaluation gate before Phase 5 | Accepted | 2026-12-07 |
| [ADR-0004](ADR-0004-document-persistence-format.md) | Document persistence: versioned JSON envelope, `.fcad`, geometry derived from feature history | Accepted | 2026-12-07 |
| [ADR-0005](ADR-0005-e2e-playwright-node20.md) | E2E framework: Playwright on Node 20 (chromium headless shell), geckodriver fallback | Accepted | 2026-12-07 |
| [ADR-0006](ADR-0006-sketch-solver-approach.md) | Sketch solver: in-house Levenberg–Marquardt, rank-based DOF, conflict-only `OverConstrained` | Accepted | 2026-12-07 |

## Conventions

- File naming: `ADR-NNNN-kebab-title.md` in this directory.
- Sections: Context / Decision / Consequences / Alternatives considered.
- Status values: `Proposed` / `Accepted` / `Superseded by ADR-NNNN`.
- Any phase that makes a binding technical choice (kernel, persistence
  format, solver approach, test framework, threading) must add an ADR.