#!/usr/bin/env bash
# Builds crates/hashing-wasm for browsers into pkg/: the WebAssembly module and its JavaScript glue.
set -euo pipefail
cd "$(dirname "$0")/../.."
cargo build --locked --release --target wasm32-unknown-unknown -p ostrakon-hashing-wasm
wasm-bindgen --target web --out-dir packages/hashing-wasm/pkg target/wasm32-unknown-unknown/release/ostrakon_hashing_wasm.wasm
