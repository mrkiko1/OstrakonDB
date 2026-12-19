# ostrakon-hashing

The two fingerprints OstrakonDB keeps for an image, the same ones Keroku computes. Apache-2.0, so any bot can copy the code or follow this description.

## SHA-256

SHA-256 of the file's bytes as received, written as 64 lowercase hex digits. It finds exact copies only: re-saving the image changes it.

## dHash

A 64 bit difference hash of the pixels, written as 16 lowercase hex digits. Two images whose hashes differ in at most 3 bits are near copies. A near match only ever flags for a person to look at, because these hashes can be forged.

1. Decode the image. PNG, JPEG and WebP as they are, GIF by its first frame.
2. Split it into 8 rows and 9 columns of cells. Cell `x` of `w` columns spans pixels `x * w / 9` up to `(x + 1) * w / 9`, in integer division, and is at least one pixel wide. Rows work the same way with 8.
3. In each cell, sample a grid of points: the step is the cell width divided by 16, in integer division and at least 1, and the same for height. Sampling starts at the cell's top left corner.
4. For each sampled pixel, widen every 8 bit channel `c` to 16 bits as `c * 257`, multiply red, green and blue by alpha as `c * a / 65535` in integer division, then take `0.299 * r + 0.587 * g + 0.114 * b` in 64 bit floats. These are the values Go's `color.Color.RGBA` gives.
5. The cell's value is the sum of its samples, added row by row and left to right, divided by their count.
6. For each row from the top and each pair of neighbouring cells from the left, append a 1 bit when the left cell is brighter than the right one, else a 0. The first bit is the most significant.

A one colour image has no dHash: when every cell is the same (to within 1e-6), the hash says nothing about the picture and would match every other flat image. Keroku's own code still returns the bits its float rounding leaves, `0101010101010101` for the test image.

## In the browser

`crates/hashing-wasm` wraps `hash_image` for WebAssembly, and `packages/hashing-wasm` builds it with wasm-bindgen. The site loads it only when someone drops an image, and sends only the two hashes.

## Matching Keroku

`vectors/` holds images and the hashes Keroku's Go code gives for them, and `tests/vectors.rs` checks this crate gets the same: PNG in 8 and 16 bits, with transparency and with a palette, JPEG from Go and from libjpeg, baseline and progressive, WebP lossy and lossless with alpha, GIF, noise, and odd, tall and tiny sizes. To regenerate them with Go, cwebp and ImageMagick installed:

```bash
crates/hashing/vectors/generate.sh ~/Desktop/Keroku/bot
```

It compiles `vectors/main.go` inside Keroku's module through `go run -overlay`, so nothing in Keroku is written.

Known limits: a GIF whose first frame is smaller than its canvas, and CMYK JPEGs, may decode differently in Go and Rust. Neither is in the vectors.
