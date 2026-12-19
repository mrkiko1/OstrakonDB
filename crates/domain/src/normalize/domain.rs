use std::fmt;
use std::net::IpAddr;

use idna::AsciiDenyList;

use super::{ParseError, input};

/// Longest domain name DNS allows, in ASCII.
pub const MAX_DOMAIN: usize = 253;
/// Unicode input may take several bytes for each ASCII character it becomes.
const MAX_INPUT: usize = 1024;
const MAX_LABEL: usize = 63;

/// A registrable domain name or a host under one, lowercase ASCII with internationalized labels in
/// punycode. Always under a public suffix the Public Suffix List knows, and never the suffix itself.
#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Domain {
    ascii: String,
    /// Byte offset where the registrable domain starts, for example 4 in `www.example.com`.
    registrable: usize,
}

impl Domain {
    pub fn parse(input: &str) -> Result<Self, ParseError> {
        let s = input::clean(input, MAX_INPUT)?;
        let s = s.strip_suffix('.').unwrap_or(s);
        if s.parse::<IpAddr>().is_ok() || s.starts_with('[') {
            return Err(ParseError::IpAddress);
        }
        let ascii = idna::domain_to_ascii_cow(s.as_bytes(), AsciiDenyList::URL)
            .map_err(|_| ParseError::InvalidDomain)?
            .into_owned();
        if ascii.len() > MAX_DOMAIN {
            return Err(ParseError::TooLong { max: MAX_DOMAIN });
        }
        if !ascii.split('.').all(valid_label) {
            return Err(ParseError::InvalidDomain);
        }
        let registrable = match psl::domain(ascii.as_bytes()) {
            Some(d) if d.suffix().is_known() => ascii.len() - d.as_bytes().len(),
            _ => return Err(ParseError::NoRegistrableDomain),
        };
        // a registered name never has an underscore; a host under it may
        if ascii[registrable..].contains('_') {
            return Err(ParseError::InvalidDomain);
        }
        Ok(Self { ascii, registrable })
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.ascii
    }

    /// The part a person registers, for example `example.com` in `www.example.com`.
    #[must_use]
    pub fn registrable(&self) -> &str {
        &self.ascii[self.registrable..]
    }

    /// How the name reads in its own script, for showing next to the ASCII form.
    #[must_use]
    pub fn to_unicode(&self) -> String {
        idna::domain_to_unicode(&self.ascii).0
    }

    /// Every name a listing could have been made under: this host, then each parent down to the
    /// registrable domain, most specific first. A listed domain matches all its subdomains.
    pub fn lookup_keys(&self) -> impl Iterator<Item = &str> {
        let starts = self.ascii[..self.registrable].match_indices('.').map(|(i, _)| i + 1);
        std::iter::once(0).chain(starts).map(|i| &self.ascii[i..])
    }
}

/// Letters, digits, underscores and hyphens, no hyphen at either end. Punycode labels pass as ASCII.
fn valid_label(label: &str) -> bool {
    (1..=MAX_LABEL).contains(&label.len())
        && !label.starts_with('-')
        && !label.ends_with('-')
        && label.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
}

impl fmt::Display for Domain {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.ascii)
    }
}

impl fmt::Debug for Domain {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Domain({})", self.ascii)
    }
}
