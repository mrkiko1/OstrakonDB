use argon2::Argon2;
use argon2::password_hash::phc::PasswordHash;
use argon2::password_hash::{PasswordHasher, PasswordVerifier};

/// A hash in the same shape as a real one, checked when an address has no account so a failed sign
/// in takes as long either way.
const DUMMY: &str = "$argon2id$v=19$m=19456,t=2,p=1$t/NUwd88RZpaDHAnQM+FFw$bHLZk4sLrKy71D9gnaRf6lyVxRt89KT3iMCY8U6xEkY";

/// Argon2id with the crate's defaults, in PHC string form. Slow on purpose: run it off the async
/// threads.
pub fn hash_password(password: &str) -> Result<String, argon2::password_hash::Error> {
    Ok(Argon2::default().hash_password(password.as_bytes())?.to_string())
}

/// Whether the password matches. With no hash, a dummy is checked and the answer is no.
#[must_use]
pub fn verify_password(password: &str, hash: Option<&str>) -> bool {
    let Ok(parsed) = PasswordHash::new(hash.unwrap_or(DUMMY)) else { return false };
    Argon2::default().verify_password(password.as_bytes(), &parsed).is_ok() && hash.is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verifies_its_own_hashes_only() {
        let hash = hash_password("correct horse battery").unwrap();
        assert!(hash.starts_with("$argon2id$"));
        assert!(verify_password("correct horse battery", Some(&hash)));
        assert!(!verify_password("correct horse batterY", Some(&hash)));
        assert!(!verify_password("correct horse battery", None));
        assert!(!verify_password("x", Some("not a hash")));
        assert_ne!(hash_password("correct horse battery").unwrap(), hash, "each hash has its own salt");
        assert!(PasswordHash::new(DUMMY).is_ok(), "the dummy must parse, or a missing account answers faster");
    }
}
