// Writes the dHash test vectors with Keroku's own DHash. generate.sh compiles it inside Keroku's
// module through -overlay, so Keroku's files are only read.
//
// Usage: main images <dir> | main hash <dir> <vectors.json>
package main

import (
	"bytes"
	"crypto/sha256"
	"encoding/hex"
	"encoding/json"
	"fmt"
	"image"
	"image/color"
	"image/color/palette"
	"image/gif"
	"image/jpeg"
	"image/png"
	"math"
	"math/rand/v2"
	"os"
	"path/filepath"

	"github.com/Kimchios/keroku/internal/imaging"
)

func main() {
	var err error
	switch {
	case len(os.Args) == 3 && os.Args[1] == "images":
		err = writeImages(os.Args[2])
	case len(os.Args) == 4 && os.Args[1] == "hash":
		err = writeVectors(os.Args[2], os.Args[3])
	default:
		err = fmt.Errorf("usage: %s images <dir> | hash <dir> <vectors.json>", os.Args[0])
	}
	if err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(1)
	}
}

// scene is a faint gradient under many solid discs with light noise, close enough to a screenshot
// or photo, with edges in most cells so the hash has bits both ways.
func scene(w, h int, seed uint64, alpha func(x, y int) uint8) *image.NRGBA {
	r := rand.New(rand.NewPCG(seed, 1))
	type disc struct{ x, y, rad, r, g, b float64 }
	discs := make([]disc, 24)
	for i := range discs {
		discs[i] = disc{r.Float64() * float64(w), r.Float64() * float64(h), (0.05 + 0.2*r.Float64()) * float64(min(w, h)),
			r.Float64() * 255, r.Float64() * 255, r.Float64() * 255}
	}
	img := image.NewNRGBA(image.Rect(0, 0, w, h))
	for y := range h {
		for x := range w {
			c := [3]float64{float64(x) * 60 / float64(w), float64(y) * 60 / float64(h), 120}
			for _, d := range discs {
				if math.Hypot(float64(x)-d.x, float64(y)-d.y) < d.rad {
					c = [3]float64{d.r, d.g, d.b}
				}
			}
			n := r.Float64()*16 - 8
			img.SetNRGBA(x, y, color.NRGBA{clamp(c[0] + n), clamp(c[1] + n), clamp(c[2] + n), alpha(x, y)})
		}
	}
	return img
}

// noise is uniform random grey, where neighbouring cells differ by little: the hardest case for two
// decoders to agree on.
func noise(w, h int, seed uint64) *image.Gray {
	r := rand.New(rand.NewPCG(seed, 2))
	img := image.NewGray(image.Rect(0, 0, w, h))
	for i := range img.Pix {
		img.Pix[i] = uint8(r.UintN(256))
	}
	return img
}

func opaque(int, int) uint8 { return 255 }

// thirds is clear on the left, a ramp in the middle and solid on the right.
func thirds(w int) func(x, y int) uint8 {
	return func(x, _ int) uint8 {
		switch {
		case x < w/3:
			return 0
		case x < 2*w/3:
			return uint8((x - w/3) * 255 / (w / 3))
		}
		return 255
	}
}

// flat is one colour, which hashes to zero.
func flat(w, h int) *image.NRGBA {
	img := image.NewNRGBA(image.Rect(0, 0, w, h))
	for i := 0; i < len(img.Pix); i += 4 {
		copy(img.Pix[i:], []uint8{90, 60, 200, 255})
	}
	return img
}

func clamp(v float64) uint8 { return uint8(max(0, min(255, v))) }

func gray16(src *image.NRGBA) *image.Gray16 {
	img := image.NewGray16(src.Bounds())
	for y := range src.Bounds().Dy() {
		for x := range src.Bounds().Dx() {
			img.Set(x, y, src.At(x, y))
		}
	}
	return img
}

// paletted maps onto the web safe colours plus one transparent entry, which PNG writes as tRNS and
// GIF as its transparent index.
func paletted(src *image.NRGBA) *image.Paletted {
	pal := append(color.Palette{color.NRGBA{}}, palette.WebSafe...)
	img := image.NewPaletted(src.Bounds(), pal)
	for y := range src.Bounds().Dy() {
		for x := range src.Bounds().Dx() {
			c := src.NRGBAAt(x, y)
			if c.A < 128 {
				img.SetColorIndex(x, y, 0)
				continue
			}
			c.A = 255
			img.SetColorIndex(x, y, uint8(1+color.Palette(palette.WebSafe).Index(c)))
		}
	}
	return img
}

func writeImages(dir string) error {
	gifFrames := []*image.Paletted{paletted(scene(160, 120, 6, thirds(160))), paletted(scene(160, 120, 7, opaque))}
	files := map[string]func(*bytes.Buffer) error{
		"photo.png": func(b *bytes.Buffer) error { return png.Encode(b, scene(300, 200, 1, opaque)) },
		"photo-q75.jpg": func(b *bytes.Buffer) error {
			return jpeg.Encode(b, scene(300, 200, 1, opaque), &jpeg.Options{Quality: 75})
		},
		"scene-q40.jpg": func(b *bytes.Buffer) error {
			return jpeg.Encode(b, scene(400, 300, 2, opaque), &jpeg.Options{Quality: 40})
		},
		"odd-size.png": func(b *bytes.Buffer) error { return png.Encode(b, scene(257, 131, 3, opaque)) },
		"alpha.png":    func(b *bytes.Buffer) error { return png.Encode(b, scene(240, 160, 4, thirds(240))) },
		"gray16.png":   func(b *bytes.Buffer) error { return png.Encode(b, gray16(scene(200, 120, 5, opaque))) },
		"palette.png":  func(b *bytes.Buffer) error { return png.Encode(b, paletted(scene(180, 140, 8, thirds(180)))) },
		"anim.gif": func(b *bytes.Buffer) error {
			return gif.EncodeAll(b, &gif.GIF{Image: gifFrames, Delay: []int{10, 10}})
		},
		"noise.png":     func(b *bytes.Buffer) error { return png.Encode(b, noise(256, 256, 12)) },
		"noise-q90.jpg": func(b *bytes.Buffer) error { return jpeg.Encode(b, noise(256, 256, 12), &jpeg.Options{Quality: 90}) },
		"tiny.png":      func(b *bytes.Buffer) error { return png.Encode(b, scene(7, 5, 9, opaque)) },
		"tall.png":      func(b *bytes.Buffer) error { return png.Encode(b, scene(40, 1000, 10, opaque)) },
		"flat.png":      func(b *bytes.Buffer) error { return png.Encode(b, flat(100, 100)) },
		"large.jpg": func(b *bytes.Buffer) error {
			return jpeg.Encode(b, scene(1600, 1200, 11, opaque), &jpeg.Options{Quality: 85})
		},
	}
	for name, encode := range files {
		var b bytes.Buffer
		if err := encode(&b); err != nil {
			return fmt.Errorf("%s: %w", name, err)
		}
		if err := os.WriteFile(filepath.Join(dir, name), b.Bytes(), 0o644); err != nil {
			return err
		}
	}
	return nil
}

type vector struct {
	File   string `json:"file"`
	SHA256 string `json:"sha256"`
	DHash  string `json:"dhash"`
}

// writeVectors hashes every image in dir the way Keroku does: the standard decoders, then DHash.
func writeVectors(dir, out string) error {
	entries, err := os.ReadDir(dir)
	if err != nil {
		return err
	}
	vectors := []vector{}
	for _, e := range entries {
		data, err := os.ReadFile(filepath.Join(dir, e.Name()))
		if err != nil {
			return err
		}
		img, _, err := image.Decode(bytes.NewReader(data))
		if err != nil {
			return fmt.Errorf("%s: %w", e.Name(), err)
		}
		sum := sha256.Sum256(data)
		vectors = append(vectors, vector{e.Name(), hex.EncodeToString(sum[:]), fmt.Sprintf("%016x", imaging.DHash(img))})
	}
	data, err := json.MarshalIndent(vectors, "", "  ")
	if err != nil {
		return err
	}
	return os.WriteFile(out, append(data, '\n'), 0o644)
}
