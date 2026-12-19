//! Accounts, their sessions and the mail they get.

use time::Duration;

use crate::label::labelled;

labelled! {
    /// Which app a session belongs to. Staff sessions also need the second factor.
    pub enum SessionScope in "session_scope" {
        Site = "site",
        Staff = "staff",
    }
}

labelled! {
    /// What a mailed link does.
    pub enum EmailPurpose in "email_purpose" {
        Confirm = "confirm",
        Reset = "reset",
    }
}

/// Password length bounds; the site's form checks the same.
pub const MIN_PASSWORD: usize = 12;
pub const MAX_PASSWORD: usize = 128;
/// Longest API key name.
pub const MAX_KEY_NAME: usize = 40;
/// Most live keys one account may hold.
pub const MAX_KEYS: i64 = 20;

impl SessionScope {
    /// How long a session lasts without use.
    #[must_use]
    pub const fn idle(self) -> Duration {
        match self {
            Self::Site => Duration::days(30),
            Self::Staff => Duration::hours(12),
        }
    }
}

impl SessionScope {
    /// How long a session lasts at most, however much it is used.
    #[must_use]
    pub const fn lifetime(self) -> Duration {
        match self {
            Self::Site => Duration::days(90),
            Self::Staff => Duration::hours(24),
        }
    }
}

impl EmailPurpose {
    /// How long a mailed link works.
    #[must_use]
    pub const fn lifetime(self) -> Duration {
        match self {
            Self::Confirm => Duration::days(2),
            Self::Reset => Duration::hours(1),
        }
    }
}

/// Why a password was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum PasswordError {
    #[error("Use at least 12 characters.")]
    TooShort,
    #[error("Use at most 128 characters.")]
    TooLong,
}

/// Checks a new password's length in characters, as the site's form does.
pub fn check_password(password: &str) -> Result<(), PasswordError> {
    match password.chars().count() {
        n if n < MIN_PASSWORD => Err(PasswordError::TooShort),
        n if n > MAX_PASSWORD => Err(PasswordError::TooLong),
        _ => Ok(()),
    }
}
