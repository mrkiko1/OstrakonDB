//! The `entries` table: candidates and published entries alike.

mod admin;
mod insert;
mod lookup;

use ostrakon_domain::{Category, DHash, EntryKind, Sha256, Status};
use time::OffsetDateTime;
use uuid::Uuid;

pub use admin::Counts;
pub use insert::Added;
pub(crate) use insert::upsert;
pub use lookup::{NEAR_LIMIT, Near};

/// One entry as stored. Exactly one of `value` and `sha256` is set, by its kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub id: Uuid,
    pub kind: EntryKind,
    pub value: Option<String>,
    pub sha256: Option<Sha256>,
    pub dhash: Option<DHash>,
    pub category: Category,
    pub status: Status,
    pub first_seen: OffsetDateTime,
    pub last_seen: OffsetDateTime,
}

/// The columns as Postgres returns them.
pub(crate) struct EntryRow {
    pub(crate) id: Uuid,
    pub(crate) kind: EntryKind,
    pub(crate) value: Option<String>,
    pub(crate) sha256: Option<Vec<u8>>,
    pub(crate) dhash: Option<i64>,
    pub(crate) category: Category,
    pub(crate) status: Status,
    pub(crate) first_seen: OffsetDateTime,
    pub(crate) last_seen: OffsetDateTime,
}

impl TryFrom<EntryRow> for Entry {
    type Error = sqlx::Error;

    fn try_from(row: EntryRow) -> Result<Self, sqlx::Error> {
        let sha256 = row
            .sha256
            .map(|b| b.try_into().map(Sha256).map_err(|_| sqlx::Error::Decode("sha256 is not 32 bytes".into())))
            .transpose()?;
        Ok(Self {
            id: row.id,
            kind: row.kind,
            value: row.value,
            sha256,
            dhash: row.dhash.map(dhash_from_db),
            category: row.category,
            status: row.status,
            first_seen: row.first_seen,
            last_seen: row.last_seen,
        })
    }
}

/// Postgres has no unsigned 64 bit type: the hash is stored as the bigint with the same bits.
const fn dhash_to_db(hash: DHash) -> i64 {
    i64::from_ne_bytes(hash.0.to_ne_bytes())
}

const fn dhash_from_db(bits: i64) -> DHash {
    DHash(u64::from_ne_bytes(bits.to_ne_bytes()))
}
