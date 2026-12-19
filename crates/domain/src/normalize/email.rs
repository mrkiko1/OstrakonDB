use std::fmt;

use super::{Domain, ParseError, input};

/// Longest address a mail server must accept.
pub const MAX_EMAIL: usize = 254;
const MAX_LOCAL: usize = 64;

/// An account's email address, all lowercase, the domain in punycode. Quoted local parts and
/// addresses at IP addresses are refused: no real account needs them.
#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Email(String);

impl Email {
    pub fn parse(input: &str) -> Result<Self, ParseError> {
        let s = input::clean(input, MAX_EMAIL)?;
        let (local, domain) = s.rsplit_once('@').ok_or(ParseError::InvalidEmail)?;
        if !valid_local(local) {
            return Err(ParseError::InvalidEmail);
        }
        let domain = Domain::parse(domain).map_err(|_| ParseError::InvalidEmail)?;
        let email = format!("{}@{domain}", local.to_ascii_lowercase());
        if email.len() > MAX_EMAIL {
            return Err(ParseError::TooLong { max: MAX_EMAIL });
        }
        Ok(Self(email))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The dot-atom form: printable ASCII without specials, dots only between characters.
fn valid_local(local: &str) -> bool {
    (1..=MAX_LOCAL).contains(&local.len())
        && !local.starts_with('.')
        && !local.ends_with('.')
        && !local.contains("..")
        && local.bytes().all(|b| b.is_ascii_alphanumeric() || b"!#$%&'*+/=?^_`{|}~.-".contains(&b))
}

impl fmt::Display for Email {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl fmt::Debug for Email {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Email(..)")
    }
}
