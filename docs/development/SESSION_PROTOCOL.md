# SESSION_PROTOCOL.md — Session Protocol for ForgeCAD

Binding procedure for every development session. Summarized in
`AGENTS.md` §6–§9; this file is the operational detail.

---

## 1. Session Startup (every session, in order)

1. Read `AGENTS.md`.
2. Read `PROJECT_STATUS.md`.
3. Read `ROADMAP.md` (current phase entry at minimum).
4. Read the current phase spec: `docs/phases/PHASE_N.md`.
5. Read the latest handoff in `sessions/` (newest filename).
6. Skim `docs/decisions/ADR_INDEX.md`; read ADRs relevant to the phase.
7. Inspect repo state: `git status`, `git log --oneline -10`.
8. Inspect the source files the phase will touch **before** changing them.

Verify documentation against reality (code wins for present facts). Form a
concise model: what exists, what works, what doesn't, what's next.

## 2. During the Session

- Execute **only** the assigned phase. No scope creep into later phases.
- Follow `ENGINEERING_STANDARDS.md` and `AGENTS.md` §4 rules.
- Record discoveries in docs/handoff notes **as they happen**.
- Context budget: assess handoff need at ~60–70% capacity; prioritize a
  safe handoff at ~80%. On compaction: re-read PROJECT_STATUS.md + latest
  handoff + git state before continuing.
- Commit small, reviewed increments. Never claim uncommitted work as
  committed.

## 3. Phase Completion Protocol

1. **Stop feature development** once phase scope is complete.
2. **Run verification:** relevant unit tests, integration tests, WASM
   build, browser verification, regression suite, performance where the
   phase requires it.
3. **Evaluate every acceptance criterion** in the phase doc individually:
   `PASS` / `FAIL` / `NOT TESTED`. Untested ≠ passing. Update the phase
   doc's criteria table in place.
4. **Review quality:** code, architecture, error handling, performance,
   memory, dependencies, security, tech debt.
5. **Update documentation:** `PROJECT_STATUS.md`, `ROADMAP.md` (status
   table), `ARCHITECTURE.md`, `CHANGELOG.md`, `KNOWN_LIMITATIONS.md`, phase
   doc completion record. Write the session handoff (template §4).
6. **Commit** completed work with a descriptive message; record the hash.
   If criteria FAIL: do not claim completion — fix, or document the
   blocker + required continuation work in the handoff.
7. **Close the phase:** set `PROJECT_STATUS.md` to:

   ```text
   Phase: X
   Status: COMPLETE
   Next Phase: X+1
   Next Action: Begin a fresh session.
   ```

8. **STOP.** Do not begin the next phase, additional features, or further
   work in this session. Report concisely: completed work, test results,
   commit hash, handoff location, exact next phase.

## 4. Handoff Template

File: `sessions/SESSION_YYYY-MM-DD_PHASE-X.md` (sequence suffix `_2`, `_3`
for multiple same-day sessions; pre-phase bootstrap uses
`SESSION_YYYY-MM-DD_PHASE-0-PRE.md`).

```markdown
# Session Handoff — YYYY-MM-DD — Phase X

## Session identification
- Date / Phase / Session number / Branch / Latest commit / Objective

## Work completed
- Features, files created/modified, decisions, discoveries

## Verification
- Commands run + exact results (tests, builds, browser, benchmarks)
- Known failures

## Current implementation state
- Working / partial / incomplete components, regressions, tech debt

## Outstanding work
- Remaining tasks, blockers, risks, dependencies

## Exact continuation instructions
- Prioritized, concrete: file paths, crates, components, commands,
  tests, expected results

## Git state
- Commit hash, branch, working tree clean?, intentional uncommitted changes
```

Quality bar: a new session continues without asking anything.
"Continue development" / "fix remaining issues" are incomplete handoffs.

---

## 5. Reusable Phase-Start Prompt (copy-paste per phase)

> Replace `X` with the phase number from `PROJECT_STATUS.md`.

```text
You are continuing the ForgeCAD project (Rust-first, browser-based
parametric CAD) in /home/nmc220/code/ForgeCAD.

Follow docs/development/SESSION_PROTOCOL.md exactly:

1. Read AGENTS.md, then PROJECT_STATUS.md, then the Phase X entry in
   ROADMAP.md.
2. Read docs/phases/PHASE_X.md (your assignment) and the newest file in
   sessions/ (latest handoff). Skim docs/decisions/ADR_INDEX.md.
3. Run git status and git log --oneline -10; verify the repo state matches
   what PROJECT_STATUS.md and the handoff claim. Investigate any mismatch
   before doing anything else.
4. Verify the prior phase is marked COMPLETE in PROJECT_STATUS.md. If it
   is not, STOP and report the discrepancy — do not start Phase X.
5. Execute ONLY Phase X, per its scope, tasks, and acceptance criteria.
   Follow ENGINEERING_STANDARDS.md and the mandatory rules in AGENTS.md.
6. Maintain context discipline: record discoveries immediately; at ~70%
   context usage prepare the handoff; never start new work at ~80%.
7. On completion, run the Phase Completion Protocol (SESSION_PROTOCOL.md
   §3): full verification, evaluate every acceptance criterion as
   PASS/FAIL/NOT TESTED, update all project docs, write the session
   handoff in sessions/, commit, and then STOP.

Do not begin Phase X+1 or any work outside Phase X in this session.
```

### Bootstrap-era note

The prompt above is for phases. For the very first phase after bootstrap,
use the same prompt with `X = 0`.