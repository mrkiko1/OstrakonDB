//! `hash_image` for JavaScript: the same code as the server, so the browser's hashes match ours.
//! The image never leaves the page; only the two hashes are sent.

use wasm_bindgen::prelude::wasm_bindgen;

/// Both hashes as lowercase hex. `dhash` is absent for a one colour image.
#[wasm_bindgen(getter_with_clone)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hashes {
    pub sha256: String,
    pub dhash: Option<String>,
}

/// Hashes a PNG, JPEG, WebP or GIF of up to 10 MB. Throws the reason as text when it cannot.
#[wasm_bindgen(js_name = hashImage)]
pub fn hash_image(bytes: &[u8]) -> Result<Hashes, String> {
    let hashes = ostrakon_hashing::hash_image(bytes).map_err(|e| e.to_string())?;
    Ok(Hashes { sha256: hashes.sha256.to_string(), dhash: hashes.dhash.map(|d| d.to_string()) })
}

#[cfg(test)]
mod tests {
    use super::hash_image;

    #[test]
    fn matches_the_vectors_and_refuses_text() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../hashing/vectors/images");
        let hashes = hash_image(&std::fs::read(dir.join("photo.png")).unwrap()).unwrap();
        assert_eq!(hashes.dhash.as_deref(), Some("3d0527efcecfce4d"));
        assert!(hash_image(b"not an image").unwrap_err().contains("PNG, JPEG, WebP or GIF"));
    }
}
