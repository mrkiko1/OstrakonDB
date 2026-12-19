use std::fmt;
use std::str::FromStr;

use image::DynamicImage;

use crate::hex::{self, HexError};
use crate::pixels::luminance;

/// Two hashes at most this many bits apart are near copies, unless a caller asks otherwise.
pub const NEAR_BITS: u32 = 3;
/// The widest distance a caller may ask for. Past this, unrelated images start to match.
pub const MAX_NEAR_BITS: u32 = 10;

/// Cells whose means differ by less than this are the same colour. Real content differs by at
/// least about 0.1 on the 16 bit scale; float rounding stays far below 1e-6.
const FLAT: f64 = 1e-6;

const ROWS: usize = 8;
const COLS: usize = 9;

/// Keroku's 64 bit difference hash, written as 16 lowercase hex digits. Bit 63 compares the first
/// two cells of the top row, bit 0 the last two of the bottom row.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DHash(pub u64);

impl DHash {
    /// The image shrunk to 9 by 8 grey cells, one bit per pair of neighbours in a row: 1 when the
    /// left cell is brighter. `None` for an image whose cells are all the same.
    #[must_use]
    pub fn of(image: &DynamicImage) -> Option<Self> {
        let cells = cells(image);
        let (lo, hi) = cells.iter().flatten().fold((f64::MAX, f64::MIN), |(lo, hi), &c| (lo.min(c), hi.max(c)));
        if hi - lo < FLAT {
            return None;
        }
        let bits = cells.iter().flat_map(|row| row.windows(2)).fold(0, |h, pair| h << 1 | u64::from(pair[0] > pair[1]));
        Some(Self(bits))
    }

    #[must_use]
    pub const fn distance(self, other: Self) -> u32 {
        (self.0 ^ other.0).count_ones()
    }

    /// Whether the two differ in at most `max` bits. `NEAR_BITS` is the usual choice.
    #[must_use]
    pub const fn is_near(self, other: Self, max: u32) -> bool {
        self.distance(other) <= max
    }
}

/// Points sampled along one side of a cell of `len` pixels, and the step between them.
const fn step(len: u32) -> u32 {
    let step = len / 16;
    if step == 0 { 1 } else { step }
}

/// Mean luminance per cell. Cell edges use integer division, every cell is at least one pixel.
fn cells(image: &DynamicImage) -> [[f64; COLS]; ROWS] {
    let (w, h) = (image.width(), image.height());
    let mut cells = [[0.0; COLS]; ROWS];
    for (y, row) in cells.iter_mut().enumerate() {
        let (y0, y1) = span(y, h, ROWS);
        for (x, cell) in row.iter_mut().enumerate() {
            let (x0, x1) = span(x, w, COLS);
            *cell = mean(image, x0, y0, x1, y1);
        }
    }
    cells
}

#[expect(clippy::cast_possible_truncation, reason = "the result is at most len, a u32")]
fn span(i: usize, len: u32, parts: usize) -> (u32, u32) {
    let at = |i: usize| (i as u64 * u64::from(len) / parts as u64) as u32;
    let start = at(i);
    (start, at(i + 1).max(start + 1))
}

/// Samples every `len / 16`th point, so a huge cell costs about the same as a small one: at most 31
/// by 31 points, reached by a 31 pixel cell, where the step is still 1. The sum runs row by row in
/// f64, the same order as Keroku, so the result is bit for bit the same.
fn mean(image: &DynamicImage, x0: u32, y0: u32, x1: u32, y1: u32) -> f64 {
    let (sx, sy) = (step(x1 - x0) as usize, step(y1 - y0) as usize);
    let mut sum = 0.0;
    let mut n = 0u32;
    for y in (y0..y1).step_by(sy) {
        for x in (x0..x1).step_by(sx) {
            sum += luminance(image, x, y);
            n += 1;
        }
    }
    sum / f64::from(n)
}

impl fmt::Display for DHash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:016x}", self.0)
    }
}

impl fmt::Debug for DHash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "DHash({self})")
    }
}

impl FromStr for DHash {
    type Err = HexError;

    fn from_str(s: &str) -> Result<Self, HexError> {
        hex::decode(s).map(|b| Self(u64::from_be_bytes(b)))
    }
}

#[cfg(test)]
mod tests {
    use image::{GrayImage, Luma};

    use super::*;

    #[test]
    fn hex_round_trip() {
        let h = DHash(0x00c3_a1f0_e4b2_d098);
        assert_eq!(h.to_string(), "00c3a1f0e4b2d098");
        assert_eq!("00c3a1f0e4b2d098".parse(), Ok(h));
        assert!("00c3a1f0e4b2d09".parse::<DHash>().is_err());
    }

    #[test]
    fn near_is_inclusive_at_three_bits() {
        let a = DHash(0);
        assert!(a.is_near(DHash(0b111), NEAR_BITS));
        assert!(!a.is_near(DHash(0b1111), NEAR_BITS));
        assert!(a.is_near(DHash(0b1111), 4));
    }

    #[test]
    fn flat_and_one_pixel_images_have_no_hash() {
        for (w, h) in [(1, 1), (100, 100), (3, 1000)] {
            let flat = DynamicImage::ImageLuma8(GrayImage::from_pixel(w, h, Luma([90])));
            assert_eq!(DHash::of(&flat), None, "{w}x{h}");
        }
    }

    #[test]
    fn a_cell_is_sampled_at_most_31_times_a_side() {
        let samples = |len: u32| len.div_ceil(step(len));
        assert_eq!((samples(16), samples(31), samples(33), samples(4000)), (16, 31, 17, 16));
        assert_eq!((1..100_000).map(samples).max(), Some(31));
    }

    #[test]
    fn brighter_left_sets_bits() {
        let ramp = GrayImage::from_fn(90, 80, |x, _| Luma([255 - u8::try_from(x).unwrap()]));
        assert_eq!(DHash::of(&DynamicImage::ImageLuma8(ramp)), Some(DHash(u64::MAX)));
        let ramp = GrayImage::from_fn(90, 80, |x, _| Luma([u8::try_from(x).unwrap()]));
        assert_eq!(DHash::of(&DynamicImage::ImageLuma8(ramp)), Some(DHash(0)));
    }
}
