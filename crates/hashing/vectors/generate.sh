#!/usr/bin/env bash
# Regenerates the test images and vectors.json with Keroku's Go DHash. Keroku is only read: main.go
# is compiled into Keroku's module through -overlay. Needs Go, cwebp and ImageMagick.
# Usage: generate.sh [path to Keroku's bot module, default ~/Desktop/Keroku/bot]
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
keroku="$(cd "${1:-$HOME/Desktop/Keroku/bot}" && pwd)"
images="$here/images"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

printf '{"Replace":{"%s/cmd/ostrakonvectors/main.go":"%s/main.go"}}' "$keroku" "$here" >"$tmp/overlay.json"
run() { (cd "$keroku" && go run -overlay "$tmp/overlay.json" ./cmd/ostrakonvectors "$@"); }

rm -rf "$images"
mkdir -p "$images"
run images "$images"

# encoders other than Go's, since real uploads rarely come from Go
cwebp -quiet -q 80 "$images/photo.png" -o "$images/photo-lossy.webp"
cwebp -quiet -lossless "$images/alpha.png" -o "$images/alpha-lossless.webp"
cwebp -quiet -q 75 "$images/alpha.png" -o "$images/alpha-lossy.webp"
magick "$images/odd-size.png" -quality 85 -sampling-factor 4:4:4 -interlace JPEG -strip "$images/progressive-444.jpg"
magick "$images/photo.png" -colorspace Gray -quality 90 -strip "$images/gray.jpg"

run hash "$images" "$here/vectors.json"
