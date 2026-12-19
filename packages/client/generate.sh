#!/usr/bin/env bash
# Writes the OpenAPI documents from the Rust code and the TypeScript types from them, into $1
# (default: this package). `moon run client:check` writes them elsewhere and compares.
set -euo pipefail
cd "$(dirname "$0")"
out="${1:-$PWD}"
mkdir -p "$out/openapi" "$out/src"
for api in public staff; do
  cargo run -q -p ostrakon-server -- openapi "$api" | bun run biome format --stdin-file-path="packages/client/openapi/$api.json" >"$out/openapi/$api.json"
  bun run openapi-typescript "$out/openapi/$api.json" -o "$out/src/$api.raw.ts" --root-types --root-types-no-schema-prefix >/dev/null
  # formatted under its real name, so Biome applies this repository's settings wherever $out is
  bun run biome format --stdin-file-path="packages/client/src/$api.ts" <"$out/src/$api.raw.ts" >"$out/src/$api.ts"
  rm "$out/src/$api.raw.ts"
done
