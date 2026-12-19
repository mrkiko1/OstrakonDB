#!/usr/bin/env bash
# Installs the tools the gate needs beyond Rust, Bun, Moon and PostgreSQL: sqlx-cli for the query
# cache and cargo-audit for the dependency audit. CI caches the result on this file's hash.
set -euo pipefail
cargo install --locked sqlx-cli --version 0.9.1 --no-default-features --features postgres,rustls
cargo install --locked cargo-audit --version 0.23.0
