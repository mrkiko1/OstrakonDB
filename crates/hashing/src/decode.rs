use std::io::Cursor;

use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, Limits};

/// Largest file accepted, checked before anything is decoded.
pub const MAX_BYTES: usize = 10 * 1024 * 1024;
/// Largest canvas accepted, read from the header before any pixel is allocated.
pub const MAX_PIXELS: u64 = 24_000_000;
/// Memory the decoder may allocate: a 24 megapixel image at 8 bits a channel, as in Keroku.
const MAX_ALLOC: u64 = 96 << 20;

/// Why an image was refused. The messages are safe to show to whoever sent it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ImageError {
    #[error("The file is too large. Images can be up to 10 MB.")]
    TooLarge,
    #[error("The image is too large. Images can be up to 24 megapixels.")]
    TooManyPixels,
    #[error("This is not an image we accept. Send a PNG, JPEG, WebP or GIF.")]
    Unsupported,
    #[error("The image could not be read. The file may be damaged or cut off.")]
    Damaged,
}

/// Decodes a PNG, JPEG, WebP or the first frame of a GIF, after checking its size and its header.
pub fn decode(bytes: &[u8]) -> Result<DynamicImage, ImageError> {
    if bytes.len() > MAX_BYTES {
        return Err(ImageError::TooLarge);
    }
    let mut reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format().map_err(|_| ImageError::Damaged)?;
    if !matches!(reader.format(), Some(ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::WebP | ImageFormat::Gif)) {
        return Err(ImageError::Unsupported);
    }
    let mut limits = Limits::default();
    limits.max_alloc = Some(MAX_ALLOC);
    reader.limits(limits);
    let decoder = reader.into_decoder().map_err(|e| refusal(&e))?;
    let (w, h) = decoder.dimensions();
    if u64::from(w) * u64::from(h) > MAX_PIXELS {
        return Err(ImageError::TooManyPixels);
    }
    DynamicImage::from_decoder(decoder).map_err(|e| refusal(&e))
}

fn refusal(err: &image::ImageError) -> ImageError {
    match err {
        image::ImageError::Limits(_) => ImageError::TooManyPixels,
        image::ImageError::Unsupported(_) => ImageError::Unsupported,
        _ => ImageError::Damaged,
    }
}
