# ADR_INDEX.md — Architecture Decision Records

ADRs record decisions that constrain future work. Format: short, numbered,
immutable once accepted (supersede with a new ADR instead of editing).

| # | Title | Status | Date |
|---|---|---|---|
| [ADR-0001](ADR-0001-documentation-governed-workflow.md) | Documentation-governed multi-session workflow | Accepted | 2026-12-07 |
| [ADR-0002](ADR-0002-defer-kernel-selection.md) | Geometry kernel selection deferred to Phase 0 evaluation | Accepted | 2026-12-07 |
| [ADR-0003](ADR-0003-geometry-kernel-truck.md) | Geometry kernel: truck for Phases 0–4, re-evaluation gate before Phase 5 | Accepted | 2026-12-07 |

## Conventions

- File naming: `ADR-NNNN-kebab-title.md` in this directory.
- Sections: Context / Decision / Consequences / Alternatives considered.
- Status values: `Proposed` / `Accepted` / `Superseded by ADR-NNNN`.
- Any phase that makes a binding technical choice (kernel, persistence
  format, solver approach, test framework, threading) must add an ADR.