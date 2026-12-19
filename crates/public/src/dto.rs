//! Entries as the API returns them. Field names match the feed's lines.

use ostrakon_domain::{Category, EntryKind, Status};
use ostrakon_index::{Near, Record};
use serde::Serialize;
use time::Date;
use uuid::Uuid;

/// A published entry.
#[derive(Debug, Clone, Serialize, utoipa::ToSchema)]
pub struct EntryOut {
    pub id: Uuid,
    #[serde(rename = "type")]
    pub kind: EntryKind,
    /// The normalized domain, or the link as `host/path`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
    /// 16 hex digits. Absent for a one colour image, which only matches exactly.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dhash: Option<String>,
    pub category: Category,
    /// `confirmed` or `verified`.
    pub tier: Status,
    pub first_seen: Date,
    pub last_seen: Date,
    /// When it expires unless it is seen again.
    pub expires_at: Date,
}

impl EntryOut {
    /// A domain or link entry, found under `value`.
    pub(crate) fn named(record: &Record, value: &str) -> Self {
        Self { value: Some(value.to_owned()), sha256: None, ..Self::unnamed(record) }
    }

    /// An image entry: its key is its file's SHA-256.
    pub(crate) fn unnamed(record: &Record) -> Self {
        let sha256 = (record.kind == EntryKind::Image).then(|| data_encoding::HEXLOWER.encode(&record.key));
        Self {
            id: Uuid::from_bytes(record.id),
            kind: record.kind,
            value: None,
            sha256,
            dhash: record.dhash.map(|d| d.to_string()),
            category: record.category,
            tier: record.tier,
            first_seen: record.first_seen,
            last_seen: record.last_seen,
            expires_at: record.expires,
        }
    }
}

/// A listed image close to the one looked up. Only ever a reason for staff to look: near hashes can
/// be forged.
#[derive(Debug, Clone, Serialize, utoipa::ToSchema)]
pub struct NearOut {
    pub entry: EntryOut,
    /// How many of the 64 bits differ.
    pub distance: u32,
}

impl From<&Near> for NearOut {
    fn from(n: &Near) -> Self {
        Self { entry: EntryOut::unnamed(&n.record), distance: n.distance }
    }
}

/// The answer to one lookup.
#[derive(Debug, Clone, Serialize, utoipa::ToSchema)]
pub struct Lookup {
    /// The matching published entry, if any. Absent means not listed, which does not make it safe.
    pub entry: Option<EntryOut>,
    /// For images only: listed images that look alike.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub near: Vec<NearOut>,
    /// The brand this domain is disguised as with look-alike characters. A hint, listed or not.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lookalike_of: Option<&'static str>,
    /// Where a short link leads, when that is what was checked.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolved: Option<String>,
}

impl Lookup {
    #[must_use]
    pub const fn of(entry: Option<EntryOut>) -> Self {
        Self { entry, near: Vec::new(), lookalike_of: None, resolved: None }
    }
}
