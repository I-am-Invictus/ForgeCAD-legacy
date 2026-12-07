# DEVELOPMENT_SETUP.md — Development Environment Setup

## 1. Current State (verified 2026-12-07, Phase 1)

| Tool | Status |
|---|---|
| Git | Installed; repo initialized (branch `main`, remote `origin`) |
| Node.js | System v18.19.1 (untouched) + **Node v20.18.1 at `~/.local/node20`** for all web tooling (ADR-0005) — put `~/.local/node20/bin` first on PATH for npm/vite/playwright |
| Rust toolchain | **rustc 1.100.1 / cargo 1.100.1** via rustup (`~/.cargo/bin`; export PATH per shell) |
| Rust components | `clippy`, `rustfmt` installed |
| WASM targets | `wasm32-unknown-unknown`, `wasm32-wasip1`, `wasm32-wasip1-threads` (+ host `aarch64-unknown-linux-gnu`) |
| wasm-bindgen-cli | **0.2.130** (matches the `wasm-bindgen` crate dependency in `forge-wasm`) |
| Web tooling | Vite 6 + React 19 + TypeScript strict (`web/`, installed via `npm install` under Node 20) |
| Browser (headless verification) | **Playwright** + chromium headless shell, WebGL via SwiftShader (ADR-0005, §5); geckodriver 0.37.1 + Firefox 161.0 + Xvfb as documented fallback (§6) |

## 2. Setup Steps (executed 2026-12-07; kept for reference)

```bash
# Rust via rustup (stable)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
rustup default stable
rustup target add wasm32-unknown-unknown
rustup component add clippy rustfmt

# Verify
rustc --version        # rustc 1.100.1
cargo --version        # cargo 1.100.1
rustup target list --installed   # includes wasm32-unknown-unknown

# wasm-bindgen CLI matching the crate version
cargo install wasm-bindgen-cli --locked   # 0.2.130
```

## 3. Toolchain Decisions (finalized, recorded here)

| Decision | Status |
|---|---|
| WASM packaging | **wasm-bindgen-cli 0.2.130 directly** (no wasm-pack): `scripts/build-wasm.sh` → `web/public/pkg` |
| Web bundler/dev server | **Vite 6** (finalized Phase 1); E2E runs against `vite preview` of the production build. Phase 0 demo preserved at `web/phase0/` (plain static serving) |
| E2E framework | **Playwright** on Node 20.18.1 (`~/.local/node20`), chromium headless shell + SwiftShader (ADR-0005, finalized Phase 1); geckodriver WebDriver fallback documented (§6) |
| Threading (single-threaded initially) | Confirmed Phase 0; still single-threaded at Phase 1 (see PERFORMANCE.md §3) |

## 4. Commands (verified 2026-12-07, Phase 1)

Canonical list: `TESTING.md` §3. Summary:

```bash
export PATH="$HOME/.cargo/bin:$HOME/.local/node20/bin:$PATH"

# Rust gates (must all pass; 51 tests at Phase 1 completion)
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# WASM engine + web bindings (after any engine change, before web build/E2E)
scripts/build-wasm.sh

# Native demo harness (analytic acceptance checks, prints timings)
cargo run -p forge-demo --release

# Web app (run in web/): typecheck, lint, production build, E2E
npm run typecheck && npm run lint && npm run build
npx playwright test          # against `vite preview` of dist/ (ADR-0005)

# Phase 0 demo (static serving; open http://127.0.0.1:8123/phase0/)
python3 -m http.server 8123 --bind 127.0.0.1 --directory web
```

## 5. Headless Browser Verification (geckodriver fallback recipe)

As of Phase 1 the primary headless path is **Playwright** (ADR-0005):
chromium headless shell installed via `npx playwright install chromium
--only-shell` under Node 20 (`~/.local/node20`), WebGL via SwiftShader,
driven by `web/playwright.config.ts` against `vite preview`. This §5
geckodriver recipe remains the documented fallback if Playwright chromium
regresses on this host.

Plain `firefox --headless --screenshot` captures at the load event, before
async WASM init finishes, and headless FF exhausts all GL drivers
(`FEATURE_FAILURE_WEBGL_EXHAUSTED_DRIVERS`). Working fallback recipe:

1. Firefox 161.0 arm64 tarball from
   `https://archive.mozilla.org/pub/firefox/releases/161.0/linux-aarch64/en-US/`
   (the `download.mozilla.org` product URLs 404 for linux-arm64).
2. geckodriver 0.37.1 (`linux-aarch64`) started **under `xvfb-run -a`** —
   WebGL only initializes with an X display + Mesa swrast.
3. Drive via WebDriver (`/session`, `/url`, `/execute/sync`, `/screenshot`);
   wait for `#status` `data-state` to become `ready`/`error`.
   Reference script: Phase 0 handoff (`/tmp/opencode/shot.py` pattern).
4. The demo page ends its module with a `ready.txt` fetch so the load event
   (and plain `--screenshot`) fires only after init completes.

## 6. Environment Notes

- If threading is ever enabled in WASM (SharedArrayBuffer), the dev server
  and any hosting must send COOP/COEP headers — document here before doing
  so.
- No secrets/tokens in the repo or environment files committed here.