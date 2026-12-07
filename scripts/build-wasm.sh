#!/usr/bin/env bash
# Build the ForgeCAD WASM engine and regenerate the web bindings.
# Usage: scripts/build-wasm.sh
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

export PATH="$HOME/.cargo/bin:$PATH"

cargo build -p forge-wasm --target wasm32-unknown-unknown --release

wasm-bindgen \
  --target web \
  --out-dir web/pkg \
  target/wasm32-unknown-unknown/release/forge_wasm.wasm

echo
echo "WASM built. Size:"
ls -l target/wasm32-unknown-unknown/release/forge_wasm.wasm web/pkg/forge_wasm_bg.wasm
gzip -c target/wasm32-unknown-unknown/release/forge_wasm.wasm | wc -c | sed 's/^/gzipped: /'
echo "Serve with: python3 -m http.server 8123 --bind 127.0.0.1 --directory web"