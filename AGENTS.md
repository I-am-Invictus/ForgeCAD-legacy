# AGENTS.md — Permanent Engineering Instructions for ForgeCAD

> **This file is loaded at the start of every session. It is the supreme
> engineering authority for this repository. If any other document conflicts
> with this file, this file wins — unless a newer, explicitly recorded
> decision (ADR or AGENTS.md edit) supersedes it.**

---

## 1. Project Identity

| Field | Value |
|---|---|
| Project name | **ForgeCAD** |
| Project type | Rust-first, browser-based parametric CAD application |
| Primary workflow | Onshape-style documents with multi-body Part Studios |
| Interaction inspiration | SolidWorks |
| Core execution environment | Browser, with a Rust/WebAssembly modeling engine |
| Repository | `/home/nmc220/code/ForgeCAD` (git, branch `main`) |

ForgeCAD is a long-running, multi-phase engineering project executed across
many independent AI sessions. **The repository is the source of truth, never
the conversation history.** A future session may have no memory of this one.

## 2. Repository Layout & Sources of Truth

```text
AGENTS.md                  <- this file: permanent rules (read first)
PROJECT_STATUS.md          <- current phase, state, blockers, next actions
ROADMAP.md                 <- all phases, dependencies, acceptance criteria
ARCHITECTURE.md            <- current implemented architecture
ENGINEERING_STANDARDS.md   <- code, build, and process standards
TESTING.md                 <- how testing works; what each phase requires
KNOWN_LIMITATIONS.md       <- known gaps, deferred scope, unresolved issues
CHANGELOG.md               <- chronological record of meaningful changes
docs/architecture/         <- subsystem design documents
docs/decisions/            <- Architecture Decision Records (ADRs)
docs/phases/PHASE_N.md     <- per-phase scope, tasks, acceptance criteria
docs/development/          <- setup + session protocol + reusable prompts
docs/handoffs/             <- handoff index/policy (files live in sessions/)
sessions/                  <- session handoff files (one per session)
crates/                    <- Rust workspace (created in Phase 0/1)
web/                       <- browser application (created in Phase 0/1)
scripts/                   <- build/test/dev helper scripts
```

Authoritative hierarchy when documents disagree:

1. `AGENTS.md` (this file)
2. `PROJECT_STATUS.md` (what is actually true right now)
3. The current `docs/phases/PHASE_N.md` (what the phase requires)
4. ADRs in `docs/decisions/`
5. Everything else

**Never assume documentation is correct without verifying the actual code.**
If documentation and code disagree, the code wins for facts about the
present; fix the documentation, and record the discrepancy in the handoff.

## 3. Architectural Principles

1. **Rust is the primary computational language.** All geometry, solving,
   feature evaluation, and document logic live in Rust.
2. **Browser UI uses TypeScript/React** where appropriate. UI is a thin
   presentation/input layer over the WASM engine.
3. **Geometry operations must use a genuine CAD geometry kernel.** B-rep
   topology, exact surfaces, and real Boolean operations. No mesh-only hacks
   standing in for solid modeling.
4. **Three.js is a rendering engine, not a substitute for B-rep geometry.**
   It tessellates and draws; it never computes geometry.
5. **Part Studios contain multiple independent solid bodies.**
6. **Each Part Studio has exactly one shared ordered feature history.**
7. **Documents support multiple independent Part Studios.**
8. **Assemblies are explicitly out of scope** for the initial roadmap
   (see `KNOWN_LIMITATIONS.md`). Do not implement them.
9. **The modeling engine must remain independent of the browser interface.**
   The Rust crates must compile and test headlessly (native) with zero DOM
   or WebGL dependencies.
10. **Performance and geometry correctness take precedence over superficial
    UI completeness.** A correct ugly box beats a beautiful fake one.

## 4. Mandatory Development Rules

- **Never implement fake CAD operations.** Every geometric result must come
  from a real kernel computation.
- **Never mark unimplemented functionality as complete.** Status updates
  must reflect verified reality only.
- **Never silently ignore geometry errors.** Kernel failures must propagate,
  be surfaced to the user, and be logged in test/handoff documentation.
- **Never bypass failing tests to claim phase completion.** A failing test
  blocks the phase. Fix it, or document the blocker explicitly.
- **Never remove existing functionality without justification** recorded in
  the CHANGELOG and handoff.
- **Never perform destructive repository operations** (`git reset --hard`,
  force-push, branch deletion, mass file deletion) without explicit user
  authorization in the current conversation.
- **Never rewrite working architecture unnecessarily.** Prefer incremental
  change. Large rewrites require an ADR.
- **Always inspect existing code before modifying it.** Read the actual
  functions, types, and tests you touch.
- **Always use version control and review changes.** Small commits, clear
  messages, `git status`/`git diff` before and after work.
- **Always preserve document compatibility or explicitly document format
  migrations.** The persisted document format is versioned; any breaking
  change requires a migration path or an explicit, documented incompatibility
  note in `KNOWN_LIMITATIONS.md`.
- **Always update project documentation after significant architectural
  changes** (same session, before the handoff).

## 5. Phase Discipline

- **Only one development phase may be actively implemented at a time.**
- Every phase must have, before implementation starts:
  - Scope
  - Dependencies
  - Implementation tasks
  - Acceptance criteria
  - Automated tests
  - Integration tests
  - Performance criteria where applicable
  - Explicit completion status
- **Do not begin another phase until the current phase has passed all of its
  acceptance criteria** (evaluated PASS / FAIL / NOT TESTED — see
  `docs/development/SESSION_PROTOCOL.md`, Phase Completion Protocol).
- Phase order: 0 → 1 → 2 → 3 → 4 → 5 → 6 → 7 → 8 (see `ROADMAP.md`).
  Dependencies are recorded per phase.

## 6. Session Discipline

Every new session MUST, in order:

1. Read `AGENTS.md` (this file).
2. Read `PROJECT_STATUS.md`.
3. Read `ROADMAP.md` (at least the current phase's entry).
4. Read the current phase specification (`docs/phases/PHASE_N.md`).
5. Read the latest handoff in `sessions/`.
6. Read relevant ADRs (`docs/decisions/ADR_INDEX.md`).
7. Inspect the repository and Git state (`git status`, `git log --oneline -10`).
8. Inspect relevant source code **before** making changes.

Do not read the entire repository indiscriminately. Use targeted inspection
guided by the current phase.

Every completed session MUST update the handoff documentation
(`sessions/SESSION_YYYY-MM-DD_PHASE-X.md`). A phase completion always ends
with a clean session boundary: the next phase begins in a fresh session.

## 7. Context Management (Limited Context Windows)

Never assume a future session remembers previous conversations, decisions,
debugging, terminal output, test failures, or architectural discussions.
Persist everything important in the repository.

Startup is context-efficient: read the hierarchy in §6, then form a concise
internal model of **what exists, what works, what does not work, what is
incomplete, and what must happen next.** Verify against real code.

Budget rules:

- Prefer targeted file inspection over dumping directories.
- Prefer concise command output; avoid re-reading unchanged documentation.
- Do not paste entire source files into context unnecessarily.
- Use focused tests during development; run the full suite at milestones.
- Record important discoveries **immediately** (notes go in the handoff or
  phase doc as you go, not at the end).
- Summarize long debugging investigations in documentation as they happen.
- At ~60–70% of practical context capacity: assess whether a handoff is
  needed. At ~80%: prioritize a safe handoff over starting new work.
- Never wait until context is nearly exhausted to record project state.

If context compaction occurs: re-read `PROJECT_STATUS.md`, re-read the
current phase handoff, re-inspect Git status, identify unfinished work, and
verify actual state before continuing. A compacted summary is never the sole
source of technical truth.

## 8. Handoff Requirements

Handoff files live in `sessions/`, named:

```text
sessions/SESSION_YYYY-MM-DD_PHASE-X.md
```

For multiple sessions on the same date, append a sequence number
(`..._2.md`, `..._3.md`). Pre-phase bootstrap sessions use
`SESSION_YYYY-MM-DD_PHASE-0-PRE.md`.

Every handoff must contain: session identification (date, phase, session
number, branch, latest commit, objective), work completed, verification
(exact test/build results), current implementation state, outstanding work,
**exact continuation instructions** (prioritized, with file paths, crate
names, commands, tests, and expected results), and Git state (commit hash,
branch, working-tree cleanliness).

**Quality bar:** a new session must be able to continue without asking the
previous model anything. "Continue development", "fix remaining issues",
"finish the current feature", and "proceed to the next phase" are incomplete
handoffs.

## 9. Phase Completion Protocol (Summary)

Full procedure: `docs/development/SESSION_PROTOCOL.md`.

1. Stop feature development once phase scope is complete.
2. Run all relevant verification (unit, integration, WASM build, browser,
   regression, performance where applicable).
3. Evaluate **every** acceptance criterion individually as PASS / FAIL /
   NOT TESTED. Never classify untested functionality as passing.
4. Review implementation quality (code, architecture, errors, performance,
   memory, dependencies, security, tech debt).
5. Update `PROJECT_STATUS.md`, `ROADMAP.md`, `ARCHITECTURE.md`,
   `CHANGELOG.md`, `KNOWN_LIMITATIONS.md`, and the phase doc. Write the
   final session handoff.
6. Commit completed work with a descriptive message; record the commit
   hash. If criteria fail, do **not** claim completion — fix or document
   the blocker.
7. Set `PROJECT_STATUS.md` to the closed-phase block (see SESSION_PROTOCOL).
8. **STOP.** Do not begin the next phase in the same session.

## 10. Tooling Baseline

- Rust toolchain and WASM target are required for Phase 0 onward
  (setup: `docs/development/DEVELOPMENT_SETUP.md`). As of bootstrap, the
  development machine has Node v18 but **no Rust toolchain installed** —
  installing it is a Phase 0 task.
- Exact build/test/dev commands are finalized in Phase 0 and recorded in
  `docs/development/DEVELOPMENT_SETUP.md` and `TESTING.md`. Until then,
  those documents describe intent, not runnable commands.

## 11. Quick Reference — What To Do Right Now

1. Determine the current phase from `PROJECT_STATUS.md`.
2. Read that phase's spec in `docs/phases/`.
3. Read the newest file in `sessions/`.
4. Execute **only** the assigned phase, following §4–§9.
5. Leave a handoff. Stop.