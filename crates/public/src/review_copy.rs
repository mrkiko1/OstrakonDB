//! A submitted image arrives as anything up to 10 MB. Review needs far less: it is hashed from the
//! original bytes, then kept as a smaller JPEG on white with every piece of metadata gone.

use std::io::Cursor;

use axum::body::Bytes;

use image::codecs::jpeg::JpegEncoder;
use image::{DynamicImage, RgbImage};
use ostrakon_hashing::{DHash, ImageError, ImageHashes, Sha256, decode};
use ostrakon_web::ApiError;
use tokio::sync::Semaphore;

/// Longest side of a review copy.
const MAX_SIDE: u32 = 1600;
const QUALITY: u8 = 85;

pub const MEDIA_TYPE: &str = "image/jpeg";

/// `prepare` off the async threads, a few images at a time.
pub async fn prepare_bounded(slots: &Semaphore, bytes: Bytes) -> Result<(ImageHashes, Vec<u8>), ApiError> {
    let _slot = slots.acquire().await.map_err(ApiError::internal)?;
    tokio::task::spawn_blocking(move || prepare(&bytes))
        .await
        .map_err(ApiError::internal)?
        .map_err(|e| ApiError::BadRequest(e.to_string()))
}

/// The hashes of the original and its review copy. Blocking work: run it off the async threads.
pub fn prepare(bytes: &[u8]) -> Result<(ImageHashes, Vec<u8>), ImageError> {
    let image = decode(bytes)?;
    let hashes = ImageHashes { sha256: Sha256::of(bytes), dhash: DHash::of(&image) };
    Ok((hashes, review_copy(&image)))
}

/// Scaled to fit 1600 pixels, transparency flattened onto white, encoded fresh as JPEG. Encoding
/// from pixels writes no EXIF, no location and no comments.
fn review_copy(image: &DynamicImage) -> Vec<u8> {
    let image = if image.width().max(image.height()) > MAX_SIDE {
        image.resize(MAX_SIDE, MAX_SIDE, image::imageops::FilterType::Triangle)
    } else {
        image.clone()
    };
    let rgba = image.to_rgba8();
    let flat = RgbImage::from_fn(image.width(), image.height(), |x, y| {
        let [r, g, b, a] = rgba.get_pixel(x, y).0;
        let over = |c: u8| {
            let blended = (u16::from(c) * u16::from(a) + 255 * (255 - u16::from(a))) / 255;
            u8::try_from(blended).unwrap_or(u8::MAX)
        };
        [over(r), over(g), over(b)].into()
    });
    let mut out = Cursor::new(Vec::new());
    // an in-memory JPEG of valid pixels cannot fail to encode
    let _ = DynamicImage::ImageRgb8(flat).write_with_encoder(JpegEncoder::new_with_quality(&mut out, QUALITY));
    out.into_inner()
}

#[cfg(test)]
mod tests {
    use image::{ImageFormat, RgbaImage};

    use super::*;

    #[test]
    fn copies_are_small_jpegs_and_hashes_come_from_the_original() {
        let big = DynamicImage::ImageRgba8(RgbaImage::from_fn(3000, 2000, |x, y| {
            [u8::try_from(x % 256).unwrap(), u8::try_from(y % 256).unwrap(), 90, 200].into()
        }));
        let mut png = Cursor::new(Vec::new());
        big.write_to(&mut png, ImageFormat::Png).unwrap();
        let png = png.into_inner();
        let (hashes, copy) = prepare(&png).unwrap();
        assert_eq!(hashes.sha256, Sha256::of(&png));
        let decoded = image::load_from_memory(&copy).unwrap();
        assert_eq!(image::guess_format(&copy).unwrap(), ImageFormat::Jpeg);
        assert_eq!((decoded.width(), decoded.height()), (1600, 1067));
        assert!(!copy.windows(4).any(|w| w == b"Exif"));
    }
}
