//! One published entry as 72 bytes.

use ostrakon_domain::{Category, DHash, EntryKind, Status};
use sha2::{Digest, Sha256};
use time::Date;

use crate::format::{RECORD, u32_at, u64_at};

/// The Julian day of 1970-01-01: dates are stored as days since then.
const EPOCH: i32 = 2_440_588;
const HAS_DHASH: u8 = 1;

/// What a domain is filed under: the SHA-256 of `domain:` and the normalized name.
#[must_use]
pub fn domain_key(value: &str) -> [u8; 32] {
    keyed("domain:", value)
}

/// What a link is filed under: the SHA-256 of `url:` and the normalized `host/path`.
#[must_use]
pub fn url_key(value: &str) -> [u8; 32] {
    keyed("url:", value)
}

fn keyed(prefix: &str, value: &str) -> [u8; 32] {
    Sha256::new().chain_update(prefix).chain_update(value).finalize().into()
}

/// A published entry. An image's key is the SHA-256 of its file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Record {
    pub key: [u8; 32],
    pub id: [u8; 16],
    pub dhash: Option<DHash>,
    pub first_seen: Date,
    pub last_seen: Date,
    pub expires: Date,
    pub kind: EntryKind,
    pub category: Category,
    pub tier: Status,
}

/// A label's code is its place in the list. New labels go at the end, so codes never move.
fn code<T: PartialEq>(all: &[T], value: &T) -> u8 {
    all.iter().position(|v| v == value).and_then(|i| u8::try_from(i).ok()).unwrap_or(u8::MAX)
}

impl Record {
    pub(crate) fn encode(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.key);
        out.extend_from_slice(&self.id);
        out.extend_from_slice(&self.dhash.map_or(0, |d| d.0).to_le_bytes());
        for date in [self.first_seen, self.last_seen, self.expires] {
            out.extend_from_slice(&(date.to_julian_day() - EPOCH).to_le_bytes());
        }
        out.push(code(EntryKind::ALL, &self.kind));
        out.push(code(Category::ALL, &self.category));
        out.push(code(&Status::PUBLISHED, &self.tier));
        out.push(if self.dhash.is_some() { HAS_DHASH } else { 0 });
    }

    /// `None` for bytes this version cannot read.
    pub(crate) fn decode(bytes: &[u8]) -> Option<Self> {
        debug_assert_eq!(bytes.len(), RECORD);
        let date = |at: usize| {
            let days = i32::from_le_bytes(u32_at(bytes, at).to_le_bytes());
            Date::from_julian_day(days.checked_add(EPOCH)?).ok()
        };
        Some(Self {
            key: bytes[0..32].try_into().ok()?,
            id: bytes[32..48].try_into().ok()?,
            dhash: (bytes[71] & HAS_DHASH != 0).then(|| DHash(u64_at(bytes, 48))),
            first_seen: date(56)?,
            last_seen: date(60)?,
            expires: date(64)?,
            kind: *EntryKind::ALL.get(usize::from(bytes[68]))?,
            category: *Category::ALL.get(usize::from(bytes[69]))?,
            tier: *Status::PUBLISHED.get(usize::from(bytes[70]))?,
        })
    }
}
