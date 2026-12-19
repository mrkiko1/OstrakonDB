#![expect(clippy::many_single_char_names, reason = "r, g, b, a and l are the channel names")]

use image::{DynamicImage, GenericImageView};

const OPAQUE: u32 = 0xffff;

/// Luminance of one pixel on Go's 16 bit scale, computed exactly as Keroku does from Go's
/// `color.Color.RGBA`: channels widened to 16 bits, then multiplied by alpha.
pub(crate) fn luminance(image: &DynamicImage, x: u32, y: u32) -> f64 {
    let [r, g, b, a] = rgba16(image, x, y);
    let [r, g, b] = [r, g, b].map(|c| f64::from(c * a / OPAQUE));
    0.299 * r + 0.587 * g + 0.114 * b
}

/// Straight (not premultiplied) 16 bit channels. Eight bit values are widened by 257 as Go does.
fn rgba16(image: &DynamicImage, x: u32, y: u32) -> [u32; 4] {
    let wide = |v: u8| u32::from(v) * 257;
    match image {
        DynamicImage::ImageLuma8(i) => {
            let l = wide(i.get_pixel(x, y)[0]);
            [l, l, l, OPAQUE]
        }
        DynamicImage::ImageLumaA8(i) => {
            let [l, a] = i.get_pixel(x, y).0.map(wide);
            [l, l, l, a]
        }
        DynamicImage::ImageRgb8(i) => {
            let [r, g, b] = i.get_pixel(x, y).0.map(wide);
            [r, g, b, OPAQUE]
        }
        DynamicImage::ImageRgba8(i) => i.get_pixel(x, y).0.map(wide),
        DynamicImage::ImageLuma16(i) => {
            let l = u32::from(i.get_pixel(x, y)[0]);
            [l, l, l, OPAQUE]
        }
        DynamicImage::ImageLumaA16(i) => {
            let [l, a] = i.get_pixel(x, y).0.map(u32::from);
            [l, l, l, a]
        }
        DynamicImage::ImageRgb16(i) => {
            let [r, g, b] = i.get_pixel(x, y).0.map(u32::from);
            [r, g, b, OPAQUE]
        }
        DynamicImage::ImageRgba16(i) => i.get_pixel(x, y).0.map(u32::from),
        // float images: none of the four accepted formats decode to these
        other => other.get_pixel(x, y).0.map(wide),
    }
}

#[cfg(test)]
mod tests {
    use image::{GrayImage, Rgba, RgbaImage};

    use super::*;

    #[test]
    fn widens_and_premultiplies_like_go() {
        let white = DynamicImage::ImageLuma8(GrayImage::from_pixel(1, 1, [255].into()));
        assert!((luminance(&white, 0, 0) - 65535.0).abs() < 1e-9);

        // Go's color.NRGBA{200, 0, 0, 128}.RGBA() gives r = 200*257*128/255 = 25800
        let red = DynamicImage::ImageRgba8(RgbaImage::from_pixel(1, 1, Rgba([200, 0, 0, 128])));
        assert!((luminance(&red, 0, 0) - 0.299 * 25800.0).abs() < 1e-9);

        let clear = DynamicImage::ImageRgba8(RgbaImage::from_pixel(1, 1, Rgba([255, 255, 255, 0])));
        assert!(luminance(&clear, 0, 0).abs() < f64::EPSILON);
    }
}
