# ADR-0004 — Document Persistence: versioned JSON envelope, `.fcad`, geometry derived from feature history

- **Status:** Accepted
- **Date:** 2026-12-07
- **Deciders:** Phase 1 session

## Context

Phase 1 must implement versioned document persistence with save/load
round-trips and a migration mechanism (`PHASE_1.md` §2.2,
`DOCUMENT_MODEL.md` §3/§6). Open questions left by the document model:

1. Payload encoding: pure JSON vs. JSON + binary geometry blob.
2. File extension / MIME type (`.forgecad`? `.fcad`?).
3. Whether documents embed kernel metadata.

A structural fact of the ForgeCAD document model decides (1): **geometry is
not authored state — it is derived state.** Bodies are created by features
in the Part Studio's ordered history, and every seed feature (and every
Phase 3 feature) is fully described by primitive parameters. The solid
geometry is therefore *reconstructed by re-evaluating the feature history
through the kernel* at load time, never stored. This is the Onshape-style
model: the document persists the history; the kernel owns the geometry.

Consequences of that model for the format:

- There is no geometry payload to encode (no tessellations, no B-rep
  blobs). The persisted object graph is small, parameter-only data.
- Round-trip equality is semantic (`DOCUMENT_MODEL.md` §4): same Part
  Studios, same ordered histories, same body identities, same parameters,
  same IDs — solids are regenerated deterministically from them.
- A binary blob would add complexity (offset tables, endianness, versioned
  blob layouts) with zero Phase 1 benefit.

## Decision

1. **Format: a single UTF-8 JSON document** with a versioned envelope:

   ```json
   {
     "format_version": 1,
     "app_version": "<forge-wasm crate version at save time>",
     "kernel": { "name": "truck" },
     "document": { ... Document tree ... }
   }
   ```

   - `format_version` (integer, starts at 1) is the **schema** version of
     the envelope + document tree. It is bumped only by schema changes;
     additive changes that keep old loaders working do not bump it until a
     migration boundary is reached.
   - `app_version` records the application build that wrote the file
     (forensics; not a loader gate).
   - `kernel.name` records the geometry kernel family that produced the
     geometry at save time (`DOCUMENT_MODEL.md` §6 recommendation: yes,
     embed kernel metadata). Exact kernel crate versions are pinned by
     `Cargo.lock`, not by the file.
2. **File extension: `.fcad`** (short, unambiguous, matches the project
   name; suggested MIME `application/x-forgecad` — informational only,
   browsers key off the extension/handle). Chosen over `.forgecad` for
   brevity in file dialogs and URLs.
3. **Loading policy** (`DOCUMENT_MODEL.md` §3, binding):
   - `format_version > SUPPORTED` → reject with a structured
     `version_too_new` error. Never guess forward.
   - `format_version < SUPPORTED` → apply the explicit migration chain
     (registry of `from_version -> migrate` functions). No migration
     registered for a version → structured `version_unsupported` error.
     Never silent guesses.
   - Any structural problem (missing fields, dangling IDs, duplicate IDs,
     invalid parameters) → structured `malformed` / `invalid_document`
     errors with context. Load validates the whole tree before the
     document is accepted; the in-memory document is never left partially
     loaded (save/load is atomic from the user's perspective).
4. **Migration mechanism ships in Phase 1** even though version 1 has no
   migrations: `forge-doc` exposes the registry + `migrate()` chain and
   negative tests prove unknown/unsupported versions fail clearly.
5. **Browser persistence UX:** File System Access API
   (`showSaveFilePicker`/`showOpenFilePicker`, `.fcad` type filter) where
   supported; download/upload fallback (blob `<a download>` + `<input
   type="file">`) otherwise. Detection is feature-sniffed at runtime; both
   paths produce/consume the same JSON text.

## Consequences

- Positive: human-debuggable files (diffable, greppable); trivially small
  for parameter-only documents; no binary-format drift risk; round-trip
  tests compare structured data directly; kernel swap (Phase 5 gate) does
  not invalidate the format (geometry is derived, kernel name is
  metadata).
- Negative: documents cannot be opened without the engine (no geometry
  inside to inspect) — acceptable, ForgeCAD is engine-first; large future
  feature parameters (e.g. Phase 2 sketch geometry) grow the JSON, which
  is fine at expected scales and can move to a side-car blob later behind
  a `format_version` bump if ever needed.
- The `.fcad` extension and the envelope shape are binding for all
  persisted files from Phase 1 onward; changes require a `format_version`
  bump + migration.

## Alternatives Considered

- **JSON + base64/binary geometry blob:** rejected — persists derived
  state, duplicates the source of truth, breaks the "history is truth"
  invariant, adds encoding/versioning complexity for zero Phase 1 value.
- **Bincode/MessagePack/Cap'n-Proto:** rejected — not human-debuggable
  (`DOCUMENT_MODEL.md` §3 prefers a debuggable envelope), adds dependencies
  to the WASM binary, and buys nothing at parameter-only scale.
- **One file per Part Studio / per body:** rejected — documents are the
  persistence root (`DOCUMENT_MODEL.md` §1); multi-file management is
  explicitly out of Phase 1 scope.