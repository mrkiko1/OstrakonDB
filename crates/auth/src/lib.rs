//! Proving who someone is: password hashes, random secrets for cookies, links and keys, and the
//! staff second factor. Nothing here touches the network or the database.

mod password;
mod secret;
mod totp;

pub use password::{hash_password, verify_password};
pub use secret::{ApiKey, KEY_PREFIX, Secret, SecretError};
pub use totp::{TOTP_STEP, Totp};
