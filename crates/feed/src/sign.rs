use std::path::Path;

use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use sha2::{Digest, Sha256};

/// The response header that carries the signature.
pub const SIGNATURE_HEADER: &str = "ostrakon-signature";
/// Put before a bundle's manifest, so its signature can never pass for a response's.
const BUNDLE_CONTEXT: &[u8] = b"ostrakon-bundle-v1\n";
/// How old a signature may be before a consumer should refuse it as a replay.
const MAX_AGE: i64 = 300;

#[derive(Debug, thiserror::Error)]
pub enum SignError {
    #[error("the feed key file could not be read: {0}")]
    KeyFile(#[from] std::io::Error),
    #[error("the feed key file must hold a 32 byte Ed25519 seed in base64")]
    KeyFormat,
    #[error("the signature header is malformed")]
    Header,
    #[error("the signature does not match")]
    Mismatch,
    #[error("the signature is more than five minutes old")]
    Stale,
}

/// Signs feed responses. The key id is named in every signature, so the key can be rotated.
pub struct FeedSigner {
    key: SigningKey,
    key_id: String,
}

impl std::fmt::Debug for FeedSigner {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "FeedSigner({})", self.key_id)
    }
}

impl FeedSigner {
    #[must_use]
    pub fn new(seed: &[u8; 32]) -> Self {
        let key = SigningKey::from_bytes(seed);
        Self { key_id: key_id(&key.verifying_key()), key }
    }

    pub fn from_file(path: &Path) -> Result<Self, SignError> {
        let text = std::fs::read_to_string(path)?;
        let bytes = data_encoding::BASE64.decode(text.trim().as_bytes()).map_err(|_| SignError::KeyFormat)?;
        let seed: [u8; 32] = bytes.try_into().map_err(|_| SignError::KeyFormat)?;
        Ok(Self::new(&seed))
    }

    #[must_use]
    pub fn key_id(&self) -> &str {
        &self.key_id
    }

    /// The public key in base64, as consumers pin it.
    #[must_use]
    pub fn public_key(&self) -> String {
        data_encoding::BASE64.encode(self.key.verifying_key().as_bytes())
    }

    /// `t=<unix seconds>,k=<key id>,s=<base64 signature of "t.body">`.
    #[must_use]
    pub fn header(&self, body: &[u8], unix_seconds: i64) -> String {
        let signature = self.key.sign(&signed_bytes(unix_seconds, body));
        format!("t={unix_seconds},k={},s={}", self.key_id, data_encoding::BASE64.encode(&signature.to_bytes()))
    }

    /// `k=<key id>,s=<base64 signature of the manifest>`, for a file, which has no time to be fresh.
    #[must_use]
    pub fn sign_bundle(&self, manifest: &[u8]) -> String {
        let signature = self.key.sign(&[BUNDLE_CONTEXT, manifest].concat());
        format!("k={},s={}", self.key_id, data_encoding::BASE64.encode(&signature.to_bytes()))
    }
}

/// What a consumer does with a response: checks the signature against the pinned key and that it is
/// fresh. Shown in the docs; the tests use it too.
pub fn verify(public_key: &[u8; 32], header: &str, body: &[u8], now: i64) -> Result<(), SignError> {
    let field = |name: &str| header.split(',').find_map(|part| part.strip_prefix(name)).ok_or(SignError::Header);
    let t: i64 = field("t=")?.parse().map_err(|_| SignError::Header)?;
    let sig = data_encoding::BASE64.decode(field("s=")?.as_bytes()).map_err(|_| SignError::Header)?;
    let sig = Signature::from_slice(&sig).map_err(|_| SignError::Header)?;
    let key = VerifyingKey::from_bytes(public_key).map_err(|_| SignError::Header)?;
    key.verify_strict(&signed_bytes(t, body), &sig).map_err(|_| SignError::Mismatch)?;
    if (now - t).abs() > MAX_AGE {
        return Err(SignError::Stale);
    }
    Ok(())
}

/// Checks a bundle's `manifest.sig` against the pinned key. The manifest then vouches for every file
/// it names by SHA-256.
pub fn verify_bundle(public_key: &[u8; 32], signature: &str, manifest: &[u8]) -> Result<(), SignError> {
    let encoded = signature.split(',').find_map(|part| part.strip_prefix("s=")).ok_or(SignError::Header)?;
    let bytes = data_encoding::BASE64.decode(encoded.trim().as_bytes()).map_err(|_| SignError::Header)?;
    let sig = Signature::from_slice(&bytes).map_err(|_| SignError::Header)?;
    let key = VerifyingKey::from_bytes(public_key).map_err(|_| SignError::Header)?;
    key.verify_strict(&[BUNDLE_CONTEXT, manifest].concat(), &sig).map_err(|_| SignError::Mismatch)
}

fn signed_bytes(t: i64, body: &[u8]) -> Vec<u8> {
    [t.to_string().as_bytes(), b".", body].concat()
}

/// The first 8 bytes of the public key's SHA-256, in hex.
fn key_id(key: &VerifyingKey) -> String {
    data_encoding::HEXLOWER.encode(&Sha256::digest(key.as_bytes())[..8])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signatures_verify_and_detect_tampering_and_replay() {
        let signer = FeedSigner::new(&[9; 32]);
        let public: [u8; 32] =
            data_encoding::BASE64.decode(signer.public_key().as_bytes()).unwrap().try_into().unwrap();
        let header = signer.header(b"{\"latest\":4212}", 1_000_000);
        assert!(header.contains(&format!("k={}", signer.key_id())));
        assert!(verify(&public, &header, b"{\"latest\":4212}", 1_000_100).is_ok());
        assert!(matches!(verify(&public, &header, b"{\"latest\":4213}", 1_000_100), Err(SignError::Mismatch)));
        assert!(matches!(verify(&public, &header, b"{\"latest\":4212}", 1_000_400), Err(SignError::Stale)));
        let forged = header.replace("t=1000000", "t=1000350");
        assert!(matches!(verify(&public, &forged, b"{\"latest\":4212}", 1_000_400), Err(SignError::Mismatch)));
        let other: [u8; 32] = *SigningKey::from_bytes(&[1; 32]).verifying_key().as_bytes();
        assert!(matches!(verify(&other, &header, b"{\"latest\":4212}", 1_000_100), Err(SignError::Mismatch)));
    }
}
