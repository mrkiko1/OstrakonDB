#!/usr/bin/env bash
# Installs the tools the gate needs beyond Rust, Bun, Moon and PostgreSQL: sqlx-cli for the query
# cache, cargo-audit for the dependency audit, and wasm-bindgen for the browser build of the hashing
# crate (its version must equal the wasm-bindgen crate's). CI caches the result on this file's hash.
set -euo pipefail
cargo install --locked sqlx-cli --version 0.9.1 --no-default-features --features postgres,rustls
cargo install --locked cargo-audit --version 0.23.0
cargo install --locked wasm-bindgen-cli --version 0.2.130
