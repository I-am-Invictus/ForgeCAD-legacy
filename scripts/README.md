# scripts/ — Build & Dev Helper Scripts

Helper scripts will land here as phases require them (planned):

| Script | Phase | Purpose |
|---|---|---|
| `build-wasm.sh` | 0/1 | Build Rust engine to WASM |
| `dev-web.sh` | 1 | Run the web dev server |
| `test-all.sh` | 1+ | Run native tests + clippy + fmt + WASM build |
| `bench.sh` | 3+ | Run criterion benchmarks |
| `e2e.sh` | 2+ | Browser E2E runs (framework decided Phase 1) |

Conventions:

- POSIX bash, `set -euo pipefail`, no secrets.
- Every script documented here with a one-line purpose when added.
- Commands referenced in `DEVELOPMENT_SETUP.md` / `TESTING.md` must exist
  here (or the docs must say they are pending).