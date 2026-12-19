# ostrakon-hashing

The two fingerprints OstrakonDB keeps for an image, the same ones Keroku computes. Apache-2.0, so any bot can copy the code or follow this description.

## SHA-256

SHA-256 of the file's bytes as received, written as 64 lowercase hex digits. It finds exact copies only: re-saving the image changes it.

## dHash

A 64 bit difference hash of the pixels, written as 16 lowercase hex digits. Two images whose hashes differ in at most 3 bits are near copies. Lookups take another distance, up to 10, with `max_distance`. A near match only ever flags for a person to look at, because these hashes can be forged.

1. Decode the image. PNG, JPEG and WebP as they are, GIF by its first frame.
2. Split it into 8 rows and 9 columns of cells. Cell `x` of `w` columns spans pixels `x * w / 9` up to `(x + 1) * w / 9`, in integer division, and is at least one pixel wide. Rows work the same way with 8.
3. In each cell, sample a grid of points: the step is the cell width divided by 16, in integer division and at least 1, and the same for height. Sampling starts at the cell's top left corner. That is between 1 and 31 points a side: a 31 pixel cell still has step 1.
4. For each sampled pixel, widen every 8 bit channel `c` to 16 bits as `c * 257`, multiply red, green and blue by alpha as `c * a / 65535` in integer division, then take `0.299 * r + 0.587 * g + 0.114 * b` in 64 bit floats. Multiplying by alpha is compositing over black, so the colour hidden under a clear pixel changes nothing. These are the values Go's `color.Color.RGBA` gives.
5. The cell's value is the sum of its samples, added row by row and left to right, divided by their count.
6. For each row from the top and each pair of neighbouring cells from the left, append a 1 bit when the left cell is brighter than the right one, else a 0. The first bit is the most significant.

A one colour image has no dHash: when every cell is the same (to within 1e-6), the hash says nothing about the picture and would match every other flat image. Keroku's own code still returns the bits its float rounding leaves, `0101010101010101` for the test image.

## Test vectors

The files are in `vectors/images`. An implementation is correct when it gets exactly these.

| File | SHA-256 | dHash |
| --- | --- | --- |
| `alpha-lossless.webp` | `cae9cff408c0a8e3b491c035834c4db10b8c6a03b57f728874671de0268b8034` | `0101030101070103` |
| `alpha-lossy.webp` | `0090b3eb873d40428700e2f34e81ada7687775e1d0cd1d322c7c96db549e7410` | `0101030101070103` |
| `alpha.png` | `9c099bc21a1714f37129bda8fea654f40c4cf179442ebfbc1eb6f2f244d67437` | `0101030101070103` |
| `anim.gif` | `3cd6d8bd2a55adde5f1112211cd9be84fd310eb9f41ef0ff6a1274357b83920a` | `0101010004050301` |
| `flat.png` | `a8aeccd8c1e12ba1a99eeb2a336a75cdc2ca4c327354464567c3840a23eb48a1` | none |
| `gray.jpg` | `18bb886fd24b71884c8cb4e1ce29f38342d80f131efd414c83b428607c57f2ea` | `3d0507efcecece0d` |
| `gray16.png` | `0e505c471187ce6a54118d510e13549999345868591a6b276268d782bdaeb94e` | `c0e8e44010102829` |
| `large.jpg` | `5cff4774f6aeee64fce00f799b1eb36bf977e3b0e877be076fee02c3ba707bad` | `0c0e0e99e32b2c24` |
| `noise-q90.jpg` | `8c9df8653c38be262621ff7f347970dae8a6969de5bc39aac5163373404a5a90` | `984d36ad99ac1254` |
| `noise.png` | `05389b4e9042f35495493cbf1f830f66238bf965e04d992acf516d2d37d533e8` | `984d36ad99ac1254` |
| `odd-size.png` | `60ae3fec06ab496696862471272a99b52d6c04a0541ec06e38ff449590fc598a` | `2d2c18107bd37171` |
| `palette.png` | `d5c3c598f2e8924f2dd9207a4308c1f6686fdedd57242e768a3a22d3c3c93be6` | `0c04060605040404` |
| `photo-lossy.webp` | `c35330fa602ad0b16480804544445145b63a9abab3d876894f48b6dbf955b663` | `3d0507efcecfce4d` |
| `photo-q75.jpg` | `9f5744144cfd40a0513fa2473836b0d1c0293a2be9b27adf7aab5105c219686f` | `3d0507efcecfce0d` |
| `photo.png` | `31421a7462b67b7140057f7f6b8a6aa44d6e063a779bc33b0026c68a1c4044e8` | `3d0527efcecfce4d` |
| `progressive-444.jpg` | `d750247f5762ee75c44ecf92db87b668da16d67451cefa425573e779d1569ac4` | `2d2c18107bd37171` |
| `scene-q40.jpg` | `6850f8e4f90912e0fd23fcad852ce49696b6f6531a039442e36f65d5b761e321` | `cd89591135b1b1f1` |
| `tall.png` | `b3f039df0f896cc17abfea2871659cdfa66e42aa33b9349c7ba1c83545540c4e` | `3631600900074310` |
| `tiny.png` | `4778d52d82b05fea7da7c23fb9d3f7ac50185d7b15c8cb978fc910b23debd3a1` | `1111212131151556` |

## In the browser

`crates/hashing-wasm` wraps `hash_image` for WebAssembly, and `packages/hashing-wasm` builds it with wasm-bindgen. The site loads it only when someone drops an image, and sends only the two hashes.

## Matching Keroku

`vectors/` holds the images, and in `vectors.json` the hashes Keroku's Go code gives for them, and `tests/vectors.rs` checks this crate gets the same: PNG in 8 and 16 bits, with transparency and with a palette, JPEG from Go and from libjpeg, baseline and progressive, WebP lossy and lossless with alpha, GIF, noise, and odd, tall and tiny sizes. To regenerate them with Go, cwebp and ImageMagick installed:

```bash
crates/hashing/vectors/generate.sh /path/to/keroku/bot
```

It compiles `vectors/main.go` inside Keroku's module through `go run -overlay`, so nothing in Keroku is written.

Known limits: a GIF whose first frame is smaller than its canvas, and CMYK JPEGs, may decode differently in Go and Rust. Neither is in the vectors.
