//! Time-based one time codes (RFC 6238): HMAC-SHA1, 6 digits, 30 second steps, as every
//! authenticator app expects.

use hmac::{Hmac, KeyInit, Mac};
use sha1::Sha1;

use crate::SecretError;

/// Seconds per code.
pub const TOTP_STEP: u64 = 30;
const DIGITS: u32 = 6;
/// Codes from one step before or after are accepted, for clocks that drift.
const DRIFT: i64 = 1;

/// A TOTP secret: 20 random bytes, shown to the person in base32.
#[derive(Clone, PartialEq, Eq)]
pub struct Totp(Vec<u8>);

impl std::fmt::Debug for Totp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Totp(..)")
    }
}

impl Totp {
    pub fn generate() -> Result<Self, SecretError> {
        let mut secret = vec![0; 20];
        getrandom::fill(&mut secret).map_err(|_| SecretError::Random)?;
        Ok(Self(secret))
    }

    #[must_use]
    pub const fn from_bytes(secret: Vec<u8>) -> Self {
        Self(secret)
    }

    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.0
    }

    /// What an authenticator app scans or is typed into.
    #[must_use]
    pub fn uri(&self, account: &str) -> String {
        let secret = data_encoding::BASE32_NOPAD.encode(&self.0);
        let label: String = account.chars().filter(|c| c.is_ascii_alphanumeric() || "@.-_+".contains(*c)).collect();
        format!("otpauth://totp/OstrakonDB:{label}?secret={secret}&issuer=OstrakonDB&algorithm=SHA1&digits=6&period=30")
    }

    /// The time step a code matches at `unix_seconds`, if any. The caller must accept each step only
    /// once, so a code cannot be used twice.
    #[must_use]
    pub fn check(&self, code: &str, unix_seconds: u64) -> Option<i64> {
        if code.len() != DIGITS as usize || !code.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let now = i64::try_from(unix_seconds / TOTP_STEP).ok()?;
        (now - DRIFT..=now + DRIFT).filter(|step| *step >= 0).find(|&step| {
            let expected = format!("{:06}", self.code_at(step.unsigned_abs()));
            expected.bytes().zip(code.bytes()).fold(0, |diff, (a, b)| diff | (a ^ b)) == 0
        })
    }

    /// The code an authenticator app shows at `unix_seconds`.
    #[must_use]
    pub fn code(&self, unix_seconds: u64) -> String {
        format!("{:06}", self.code_at(unix_seconds / TOTP_STEP))
    }

    fn code_at(&self, step: u64) -> u32 {
        let mut mac = Hmac::<Sha1>::new_from_slice(&self.0).expect("HMAC takes a key of any length");
        mac.update(&step.to_be_bytes());
        let digest = mac.finalize().into_bytes();
        let offset = usize::from(digest[digest.len() - 1] & 0x0f);
        let word = u32::from_be_bytes([digest[offset], digest[offset + 1], digest[offset + 2], digest[offset + 3]]);
        (word & 0x7fff_ffff) % 10u32.pow(DIGITS)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// RFC 6238, appendix B, SHA-1, cut to 6 digits.
    #[test]
    fn rfc_vectors() {
        let totp = Totp::from_bytes(b"12345678901234567890".to_vec());
        for (time, code) in
            [(59, "287082"), (1_111_111_109, "081804"), (1_234_567_890, "005924"), (20_000_000_000, "353130")]
        {
            assert_eq!(totp.check(code, time), Some(i64::try_from(time / 30).unwrap()), "{time}");
        }
    }

    #[test]
    fn allows_one_step_of_drift_and_no_more() {
        let totp = Totp::from_bytes(b"12345678901234567890".to_vec());
        assert_eq!(totp.check("287082", 59 + 30), Some(1));
        assert_eq!(totp.check("287082", 59 + 60), None);
        assert_eq!(totp.check("28708", 59), None);
        assert_eq!(totp.check("28708a", 59), None);
        assert!(Totp::generate().unwrap().uri("a@b.com").contains("issuer=OstrakonDB"));
    }
}
