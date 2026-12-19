use std::path::Path;

use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};

const NONCE: usize = 24;

/// What a sealed value is for. It is bound into the seal, so a value sealed for one purpose cannot
/// be opened as another.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Purpose {
    /// The key of one evidence file.
    FileKey,
    /// A staff member's TOTP secret.
    Totp,
    /// The contents of an evidence file, under its own key.
    File,
}

impl Purpose {
    const fn label(self) -> &'static [u8] {
        match self {
            Self::FileKey => b"ostrakon file key",
            Self::Totp => b"ostrakon totp",
            Self::File => b"ostrakon file",
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum VaultError {
    #[error("the master key file could not be read: {0}")]
    KeyFile(#[from] std::io::Error),
    #[error("the master key file must hold 32 bytes in base64")]
    KeyFormat,
    #[error("a sealed value was altered, or sealed with another key")]
    Tampered,
    #[error("the system random number generator failed")]
    Random,
}

/// Seals and opens values under one 256 bit key.
pub struct Vault {
    cipher: XChaCha20Poly1305,
}

impl std::fmt::Debug for Vault {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Vault(..)")
    }
}

impl Vault {
    #[must_use]
    pub fn new(key: &[u8; 32]) -> Self {
        Self { cipher: XChaCha20Poly1305::new(key.into()) }
    }

    /// Reads a key written as base64, as `scripts/secrets.sh` writes it.
    pub fn from_file(path: &Path) -> Result<Self, VaultError> {
        let text = std::fs::read_to_string(path)?;
        let bytes = data_encoding::BASE64.decode(text.trim().as_bytes()).map_err(|_| VaultError::KeyFormat)?;
        let key: [u8; 32] = bytes.try_into().map_err(|_| VaultError::KeyFormat)?;
        Ok(Self::new(&key))
    }

    /// A fresh random key, for one file.
    pub fn random_key() -> Result<[u8; 32], VaultError> {
        let mut key = [0; 32];
        getrandom::fill(&mut key).map_err(|_| VaultError::Random)?;
        Ok(key)
    }

    /// The nonce followed by the ciphertext.
    pub fn seal(&self, purpose: Purpose, plaintext: &[u8]) -> Result<Vec<u8>, VaultError> {
        let mut nonce = [0; NONCE];
        getrandom::fill(&mut nonce).map_err(|_| VaultError::Random)?;
        let sealed = self
            .cipher
            .encrypt(&XNonce::from(nonce), Payload { msg: plaintext, aad: purpose.label() })
            .map_err(|_| VaultError::Random)?;
        Ok([&nonce[..], &sealed].concat())
    }

    pub fn open(&self, purpose: Purpose, sealed: &[u8]) -> Result<Vec<u8>, VaultError> {
        let (nonce, ciphertext) = sealed.split_at_checked(NONCE).ok_or(VaultError::Tampered)?;
        let nonce: [u8; NONCE] = nonce.try_into().map_err(|_| VaultError::Tampered)?;
        self.cipher
            .decrypt(&XNonce::from(nonce), Payload { msg: ciphertext, aad: purpose.label() })
            .map_err(|_| VaultError::Tampered)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opens_what_it_sealed_and_nothing_else() {
        let vault = Vault::new(&[7; 32]);
        let sealed = vault.seal(Purpose::Totp, b"secret").unwrap();
        assert_eq!(vault.open(Purpose::Totp, &sealed).unwrap(), b"secret");
        assert!(matches!(vault.open(Purpose::FileKey, &sealed), Err(VaultError::Tampered)));
        assert!(matches!(Vault::new(&[8; 32]).open(Purpose::Totp, &sealed), Err(VaultError::Tampered)));
        let mut bent = sealed.clone();
        *bent.last_mut().unwrap() ^= 1;
        assert!(matches!(vault.open(Purpose::Totp, &bent), Err(VaultError::Tampered)));
        assert!(matches!(vault.open(Purpose::Totp, b"short"), Err(VaultError::Tampered)));
        assert_ne!(vault.seal(Purpose::Totp, b"secret").unwrap(), sealed, "every seal has its own nonce");
    }
}
