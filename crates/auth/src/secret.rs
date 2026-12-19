use std::fmt;

use sha2::{Digest, Sha256};

/// Every API key starts with this, so leaked keys are easy to find in code and logs.
pub const KEY_PREFIX: &str = "ost_live_";
const BYTES: usize = 32;

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum SecretError {
    #[error("the system random number generator failed")]
    Random,
}

/// A random 256 bit secret, written as 43 characters of unpadded base64url. Only its SHA-256 is
/// ever stored, so the database alone cannot be used to sign in or call the API.
#[derive(Clone, PartialEq, Eq)]
pub struct Secret(String);

impl Secret {
    pub fn new() -> Result<Self, SecretError> {
        let mut bytes = [0; BYTES];
        getrandom::fill(&mut bytes).map_err(|_| SecretError::Random)?;
        Ok(Self(data_encoding::BASE64URL_NOPAD.encode(&bytes)))
    }

    /// What is stored and looked up.
    #[must_use]
    pub fn hash(&self) -> [u8; 32] {
        hash(&self.0)
    }

    /// The hash of a secret presented back, from a cookie or a link.
    #[must_use]
    pub fn hash_of(presented: &str) -> [u8; 32] {
        hash(presented)
    }

    /// The text to hand out once: in a cookie, a link or a key.
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret(..)")
    }
}

/// The SHA-256 a presented secret is looked up by. Anything may be passed: a wrong secret simply
/// matches nothing.
#[must_use]
pub fn hash(presented: &str) -> [u8; 32] {
    Sha256::digest(presented.as_bytes()).into()
}

/// An API key: the prefix and a secret.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiKey {
    secret: Secret,
}

impl ApiKey {
    pub fn new() -> Result<Self, SecretError> {
        Ok(Self { secret: Secret::new()? })
    }

    /// The whole key, shown once.
    #[must_use]
    pub fn expose(&self) -> String {
        format!("{KEY_PREFIX}{}", self.secret.expose())
    }

    #[must_use]
    pub fn hash(&self) -> [u8; 32] {
        hash(&self.expose())
    }

    /// The last four characters, shown next to the key's name.
    #[must_use]
    pub fn hint(&self) -> String {
        let s = self.secret.expose();
        s[s.len() - 4..].to_owned()
    }

    /// The hash of a key presented in a request, if it has the key's shape.
    #[must_use]
    pub fn presented_hash(presented: &str) -> Option<[u8; 32]> {
        let body = presented.strip_prefix(KEY_PREFIX)?;
        let shaped = body.len() == 43 && body.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
        shaped.then(|| hash(presented))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_hash_the_same_when_presented() {
        let key = ApiKey::new().unwrap();
        let text = key.expose();
        assert!(text.starts_with("ost_live_") && text.len() == 52);
        assert_eq!(ApiKey::presented_hash(&text), Some(key.hash()));
        assert!(text.ends_with(&key.hint()));
        assert_eq!(ApiKey::presented_hash("ost_live_short"), None);
        assert_eq!(ApiKey::presented_hash(&text.replace("ost_live_", "ost_test_")), None);
        assert_ne!(Secret::new().unwrap(), Secret::new().unwrap());
        assert_eq!(format!("{:?}", Secret::new().unwrap()), "Secret(..)");
    }
}
