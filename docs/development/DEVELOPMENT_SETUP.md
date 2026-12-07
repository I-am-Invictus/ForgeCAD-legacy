# DEVELOPMENT_SETUP.md — Development Environment Setup

## 1. Current State (verified 2026-12-07)

| Tool | Status |
|---|---|
| Git | Installed; repo initialized (branch `main`, remote `origin`) |
| Node.js | v18.19.1 installed |
| Rust toolchain | **NOT INSTALLED** — Phase 0 installs it (KL-001) |
| WASM target | Not installed — Phase 0 adds `wasm32-unknown-unknown` |

## 2. Phase 0 Setup Steps (to be executed and then verified here)

```bash
# Rust via rustup (stable)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
rustup default stable
rustup target add wasm32-unknown-unknown

# Verify
rustc --version
cargo --version
rustup target list --installed   # must include wasm32-unknown-unknown
```

Record the exact `rustc`/`cargo` versions printed here once installed.

## 3. Toolchain Decisions (finalized in Phase 0/1, recorded here)

| Decision | Status |
|---|---|
| WASM packaging (wasm-pack vs. trunk vs. custom) | Phase 0 |
| Web bundler/dev server (Vite planned) | Phase 1 |
| E2E framework (Playwright planned) | Phase 1 |
| Threading (single-threaded initially) | Phase 0/1 (see PERFORMANCE.md §3) |

## 4. Commands (placeholders until Phases 0/1 finalize them)

```bash
# Rust (workspace created in Phase 0/1)
cargo test --workspace
cargo clippy --workspace -- -D warnings
cargo fmt --check
cargo bench            # where benchmarks exist

# WASM + web (finalize in Phase 0/1; scripts land in scripts/)
# e.g.: scripts/build-wasm.sh, scripts/dev-web.sh — TBD
```

Until these exist, follow the current phase doc's verification section.

## 5. Environment Notes

- If threading is ever enabled in WASM (SharedArrayBuffer), the dev server
  and any hosting must send COOP/COEP headers — document here before doing
  so.
- No secrets/tokens in the repo or environment files committed here.