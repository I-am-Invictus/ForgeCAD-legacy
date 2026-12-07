# SESSION_2026-12-07_PHASE-0.md — Phase 0: Technical Foundation

## 1. Session identification

| Field | Value |
|---|---|
| Date | 2026-12-07 |
| Phase | Phase 0 — Technical Foundation |
| Session number | 2 (bootstrap was `SESSION_2026-12-07_PHASE-0-PRE.md`) |
| Branch | `main` |
| Base commit | `218c328` (bootstrap handoff) |
| Phase commit | `9d10f09` (all code + docs) |
| Handoff commit | this file (second commit, immediately following) |
| Objective | Execute Phase 0 end to end: kernel evaluation → ADR-0003, Rust workspace, WASM bridge, browser demo with Three.js, structured error propagation, benchmarks, docs, handoff |

## 2. Work completed

### 2.1 Toolchain (KL-001 resolved)
- rustup stable: **rustc/cargo 1.100.1** (`~/.cargo/bin`; must `export
  PATH="$HOME/.cargo/bin:$PATH"` in every shell).
- Targets: `aarch64-unknown-linux-gnu`, `wasm32-unknown-unknown`,
  `wasm32-wasip1`, `wasm32-wasip1-threads`. Components: `clippy`, `rustfmt`.
- `wasm-bindgen-cli` **0.2.130** installed via `cargo install
  wasm-bindgen-cli --locked` (pinned to the crate version in `forge-wasm`).

### 2.2 Kernel evaluation → ADR-0003 (KL-002, KL-003 resolved)
- Evaluated **truck family** (truck-modeling 0.6.0, truck-shapeops 0.4.0,
  truck-topology 0.6.0, truck-polymesh 0.6.0; Apache-2.0) vs **cadrum 0.9.3**
  (OCCT bindings; LGPL-2.1) with native probes, WASM builds, and browser
  runs. Full measurements + failure chains:
  `docs/decisions/ADR-0003-geometry-kernel-truck.md`.
- **Decision: truck for Phases 0–4**, behind `forge-kernel`; mandatory
  re-evaluation gate before Phase 5; cadrum/OCCT fallback.
- cadrum cannot build `wasm32-unknown-unknown` on this arm64 host (four
  verified chains, logged in ADR-0003 and KNOWN_LIMITATIONS KL-007).
- Key truck findings baked into the adapter:
  - No mass properties → volume/area via tessellation-boundary integration
    (divergence theorem / triangle-area sum); exact for planar solids;
    validated analytically.
  - truck-shapeops exports only `and`/`or`; difference = `and(a, not(b))`;
    `BOOLEAN_TOLERANCE = 1e-4`.
  - **Boolean degeneracy root-caused:** coplanar overlapping faces → `or`
    returns `None` at tolerances 1e-4…0.1; coincident solids → panic in
    truck-topology `lib.rs:186` (`RemoveTry::remove_try`,
    `Error::NotSimpleWire`). Adapter catches panics at the boundary →
    `KernelError::OperationFailed`; regression tests
    `coplanar_union_is_structured_error`,
    `coincident_union_panic_is_structured_error`.
  - Edges are not shared across faces (box = 24 edges) — feature code must
    not assume face-shared edges (KL-006).

### 2.3 Rust workspace
- `crates/forge-kernel` — dependency-free facade: `GeometryKernel` trait,
  `KernelError{kind,context}` (+`KernelErrorKind`, `as_str()`), `Mesh`,
  `SolidHandle(u32)`.
- `crates/forge-kernel-truck` — truck adapter (solid handles, extrude,
  booleans, tessellation, volume/area integration, panic-catching boundary).
- `crates/forge-demo` — native demo harness (`main.rs`) + analytic
  acceptance tests (`tests/demo.rs`, 6 tests) + lib API (`run_*` helpers).
- `crates/forge-wasm` — wasm-bindgen bridge: `WasmKernel`, `TriMesh`
  (flat `positions()/normals()/indices()/triangle_count()`); errors thrown
  as JS strings `"[kind] context"`.
- Root `Cargo.toml` workspace includes all four; `Cargo.lock` committed.

### 2.4 WASM + browser demo (AC-0.6, AC-0.7)
- `scripts/build-wasm.sh`: cargo wasm release build + `wasm-bindgen --target
  web --out-dir web/pkg`. Output: 1,533,163 B cargo artifact; browser-facing
  `web/pkg/forge_wasm_bg.wasm` 1,112,109 B raw / **260,825 B gzipped**
  (budget ≤ 15 MB — PASS with large margin).
- `web/index.html`: importmap → vendored Three.js **0.187.0**
  (`web/vendor/three.module.js` + `three.core.js` + LICENSE, MIT); builds
  box 2×3×4, extrude 4×3×5, union/difference/intersection of two 10³ boxes
  (second profile at z=5 — **never coplanar**, see §2.2); self-verifying
  status overlay (`data-state="ready"|"error"`); in-browser error demo
  (`make_box(-1,2,3)` → `[invalid_input] …`); orbit animation;
  `window.__forgePerf`. Ends with a `ready.txt` fetch so the load event (and
  plain `--screenshot`) fires only after async WASM init completes.
- `web/pkg/` is gitignored (generated; regenerate via the script).
- Evidence screenshot: `docs/phases/phase0-demo-render.png` — six
  kernel-tessellated solids render; overlay shows all five PASS lines plus
  the captured structured error.

### 2.5 Headless browser verification recipe (needed again in Phase 1)
Plain `firefox --headless --screenshot` captures at load (before async init)
and headless FF exhausts GL drivers (`FEATURE_FAILURE_WEBGL_EXHAUSTED_DRIVERS`).
Working recipe (all artifacts were in `/tmp/opencode`, now gone — recreate):
1. Firefox **161.0** arm64 tarball:
   `https://archive.mozilla.org/pub/firefox/releases/161.0/linux-aarch64/en-US/firefox-161.0.tar.xz`
   (`download.mozilla.org` product URLs 404 for linux-arm64/aarch64).
2. geckodriver **0.37.1** `linux-aarch64` from GitHub releases, started under
   **`xvfb-run -a`** (`sudo apt-get install -y xvfb`; Mesa `swrast_dri.so`
   present). WebGL initializes only with an X display.
3. Drive via WebDriver JSON API (`/session`, `/url`, `/execute/sync`,
   `/screenshot`); poll `#status` `dataset.state` until `ready`/`error`.
   W3C responses nest payloads under `value` (geckodriver quirk that cost
   debugging time). One session at a time — `DELETE /session/{id}` in a
   `finally`, or restart geckodriver ("Session is already started").
4. Reference capture script pattern: create session with
   `moz:firefoxOptions.binary` → point at the extracted Firefox; prefs
   `webgl.force-enabled` etc. are unnecessary once Xvfb is used.

### 2.6 Documentation
- `ADR-0003` written + indexed; `PHASE_0.md` COMPLETE with §7 tables and
  AC results; `PROJECT_STATUS.md`, `ROADMAP.md`, `ARCHITECTURE.md`,
  `CHANGELOG.md`, `KNOWN_LIMITATIONS.md` (KL-001/2/3 resolved; KL-005/6/7
  added), `DEVELOPMENT_SETUP.md` (versions, commands, headless recipe),
  `.gitignore` (`/target`, `/web/pkg`).

## 3. Verification (exact results)

```text
cargo fmt --all -- --check                                  → clean
cargo clippy --workspace --all-targets -- -D warnings        → clean
  (future-incompat notes only for transitive nom 3.2.1 / quick-xml 0.22.0)
cargo test --workspace                                       → 10 passed, 0 failed
  forge-demo: box_analytic, extrude_analytic, booleans_analytic,
    tessellated_box_mesh, error_propagation_structured,
    unknown_handle_is_structured_error
  forge-kernel-truck: box_rejects_non_positive_size,
    empty_kernel_rejects_unknown_handles,
    coplanar_union_is_structured_error,
    coincident_union_panic_is_structured_error
cargo run -p forge-demo --release                            → ALL CHECKS PASSED
  box V=24 A=52 faces=6 edges=24; extrude V=60 A=94; union 1875;
  difference 875; intersection 125; tessellate 12 tris; 5 structured errors
scripts/build-wasm.sh                                        → 260,825 B gzipped
Headless FF 161 (Xvfb) capture of web/index.html             → STATE: ready
  overlay: PASS ×5, ALL KERNEL CHECKS PASSED,
  error demo: [invalid_input] make_box: all dimensions must be positive…
  __forgePerf: wasmLoadMs 52–62, firstRenderMs 209–301
```

## 4. Current implementation state

- Working: box/extrude/union/difference/intersection/tessellate/volume/area
  natively and in-browser; structured error propagation across the WASM
  boundary; demo page self-verifies on load.
- Not implemented (by design, later phases): documents/persistence,
  features/history, sketches, selection, product UI, fillet/chamfer/shell,
  STEP, mass properties beyond tessellation integration, edge-sharing
  topology.
- Known traps: coplanar/coincident Boolean operands fail by design (KL-005);
  `web/pkg` must be regenerated after any `forge-wasm` change; PATH export
  for cargo in every shell.

## 5. Outstanding work / follow-ups

- Phase 1 (next session): `docs/phases/PHASE_1.md` — document model,
  persistence versioning, product UI shell. The Phase 0 WASM boundary
  (`forge-wasm` + `web/`) is the reference pattern to extend, not replace.
- Phase 1 E2E: Playwright needs Node 20+ (current 18.19.1); interim path is
  the geckodriver recipe (§2.5). Decide and record in Phase 1.
- Future-incompat warnings from truck transitive deps (`nom 3.2.1`,
  `quick-xml 0.22.0`): watch at dependency bumps; not actionable now.
- Phase 5 kernel gate (ADR-0003 decision 5) — do not forget it when Phase 5
  planning starts.

## 6. Exact continuation instructions (Phase 1 session)

1. Read, in order: `AGENTS.md`, `PROJECT_STATUS.md`, `ROADMAP.md` (Phase 1
   entry), `docs/phases/PHASE_1.md`, this handoff,
   `docs/decisions/ADR_INDEX.md` (ADR-0002/0003), then `git log --oneline -5`
   and `git status`.
2. Environment: `export PATH="$HOME/.cargo/bin:$PATH"`; run the three gates
   (`cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --
   -D warnings`, `cargo test --workspace`) — expect clean + 10 passed before
   touching anything.
3. Rebuild WASM after any `forge-wasm` change: `./scripts/build-wasm.sh`
   (expect `gzipped: ~260825`).
4. Serve + capture: `python3 -m http.server 8123 --bind 127.0.0.1 --directory
   web` (run detached, e.g. `setsid … </dev/null >log 2>&1 &`), then the
   headless recipe §2.5; expect overlay `STATE: ready` + ALL KERNEL CHECKS
   PASSED.
5. Begin Phase 1 per its spec only. Do not start Phase 2 in the same session.
6. Close the session with the Phase Completion Protocol
   (`docs/development/SESSION_PROTOCOL.md`) and a handoff in `sessions/`.

## 7. Git state

- Branch `main`; phase commit `9d10f09`; working tree clean after this
  handoff commit; remote `origin/main` is 3 commits behind (not pushed —
  pushing was not requested).