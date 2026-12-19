//! Entries as the API returns them. Field names match the feed's lines.

use ostrakon_domain::{Category, EntryKind, Status};
use ostrakon_store::{Entry, Near};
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

impl From<&Entry> for EntryOut {
    fn from(e: &Entry) -> Self {
        Self {
            id: e.id,
            kind: e.kind,
            value: e.value.clone(),
            sha256: e.sha256.map(|s| s.to_string()),
            dhash: e.dhash.map(|d| d.to_string()),
            category: e.category,
            tier: e.status,
            first_seen: e.first_seen.date(),
            last_seen: e.last_seen.date(),
            expires_at: (e.last_seen + e.kind.lifetime()).date(),
        }
    }
}

/// A listed image within 3 bits of the one looked up. Only ever a reason for staff to look: near
/// hashes can be forged.
#[derive(Debug, Clone, Serialize, utoipa::ToSchema)]
pub struct NearOut {
    pub entry: EntryOut,
    pub distance: u32,
}

impl From<&Near> for NearOut {
    fn from(n: &Near) -> Self {
        Self { entry: EntryOut::from(&n.entry), distance: n.distance }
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
}

impl Lookup {
    #[must_use]
    pub fn of(entry: Option<&Entry>) -> Self {
        Self { entry: entry.map(EntryOut::from), near: Vec::new() }
    }
}
