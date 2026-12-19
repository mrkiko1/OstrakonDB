//! Fingerprints for scam images: SHA-256 of the file for exact copies and Keroku's 64 bit
//! difference hash of the pixels for near copies. The algorithm is described in README.md.

mod decode;
mod dhash;
mod hex;
mod pixels;
#[cfg(feature = "serde")]
mod serde;
mod sha256;

pub use decode::{ImageError, MAX_BYTES, MAX_PIXELS, decode};
pub use dhash::{DHash, MAX_NEAR_BITS, NEAR_BITS};
pub use hex::HexError;
pub use sha256::Sha256;

/// Both fingerprints of one image file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ImageHashes {
    pub sha256: Sha256,
    /// `None` when every cell is the same, as in a one colour image: such a hash says nothing about
    /// the picture and would match every other flat image.
    pub dhash: Option<DHash>,
}

/// Decodes `bytes` within the limits and hashes them.
pub fn hash_image(bytes: &[u8]) -> Result<ImageHashes, ImageError> {
    let image = decode(bytes)?;
    Ok(ImageHashes { sha256: Sha256::of(bytes), dhash: DHash::of(&image) })
}
