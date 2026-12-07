# sessions/ — Session Handoff Files

One handoff file per development session. **These files are how knowledge
survives between sessions** — assume no session remembers any conversation.

## Naming

```text
SESSION_YYYY-MM-DD_PHASE-X.md          # normal phase session
SESSION_YYYY-MM-DD_PHASE-X_2.md        # second session same day/phase
SESSION_YYYY-MM-DD_PHASE-0-PRE.md      # pre-phase bootstrap sessions
```

Newest file = latest state. `PROJECT_STATUS.md` always points to the latest.

## Required contents

See the template in `docs/development/SESSION_PROTOCOL.md` §4: session
identification, work completed, verification (exact results), current
implementation state, outstanding work, **exact continuation instructions**,
Git state.

## Rules

- Written at the end of every session (and earlier if context budget
  demands — AGENTS.md §7).
- Must let a fresh session continue without asking anything.
- Commit the handoff (it may be a second commit after the phase commit;
  record both hashes accurately).