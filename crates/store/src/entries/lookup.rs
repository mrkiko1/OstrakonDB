//! Lookups consumers make. They only ever see published entries: a candidate never leaves here.

use ostrakon_domain::{Category, DHash, Domain, EntryKind, NEAR_BITS, Sha256, Status, Url};

use super::{Entry, EntryRow, dhash_to_db};
use crate::Store;

/// Most near copies returned for one image.
pub const NEAR_LIMIT: i64 = 10;

/// The near search relies on four 16 bit bands: hashes within `NEAR_BITS` must share one.
const BANDS: u32 = 4;
const _: () = assert!(NEAR_BITS < BANDS, "widen the dHash bands in the entries migration");

/// A published image within `NEAR_BITS` of the one looked up.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Near {
    pub entry: Entry,
    pub distance: u32,
}

impl Store {
    /// The most specific published listing of this host or any parent down to its registrable
    /// domain: `login.scam.com` finds a listing of `scam.com`.
    pub async fn find_domain(&self, domain: &Domain) -> Result<Option<Entry>, sqlx::Error> {
        let keys: Vec<&str> = domain.lookup_keys().collect();
        self.find_value(EntryKind::Domain, &keys).await
    }

    pub async fn find_url(&self, url: &Url) -> Result<Option<Entry>, sqlx::Error> {
        self.find_value(EntryKind::Url, &[url.as_str()]).await
    }

    async fn find_value(&self, kind: EntryKind, keys: &[&str]) -> Result<Option<Entry>, sqlx::Error> {
        sqlx::query_as!(
            EntryRow,
            r#"select id, kind as "kind: EntryKind", value, sha256, dhash, category as "category: Category",
                status as "status: Status", first_seen, last_seen
            from entries
            where kind = $1 and value = any($2) and status = any($3)
            order by length(value) desc
            limit 1"#,
            kind as EntryKind,
            keys as &[&str],
            &Status::PUBLISHED[..] as &[Status],
        )
        .fetch_optional(&self.pool)
        .await?
        .map(Entry::try_from)
        .transpose()
    }

    /// The published entry for this exact file.
    pub async fn find_image(&self, sha256: Sha256) -> Result<Option<Entry>, sqlx::Error> {
        sqlx::query_as!(
            EntryRow,
            r#"select id, kind as "kind: EntryKind", value, sha256, dhash, category as "category: Category",
                status as "status: Status", first_seen, last_seen
            from entries
            where sha256 = $1 and status = any($2)"#,
            &sha256.0[..],
            &Status::PUBLISHED[..] as &[Status],
        )
        .fetch_optional(&self.pool)
        .await?
        .map(Entry::try_from)
        .transpose()
    }

    /// Published images within `NEAR_BITS` of `dhash`, nearest first, at most `NEAR_LIMIT`. A near
    /// match only ever flags for staff: near hashes can be forged.
    pub async fn find_near(&self, dhash: DHash) -> Result<Vec<Near>, sqlx::Error> {
        let rows = sqlx::query_as!(
            EntryRow,
            r#"select id, kind as "kind: EntryKind", value, sha256, dhash, category as "category: Category",
                status as "status: Status", first_seen, last_seen
            from entries
            where dhash is not null
                and (dhash_band(dhash, 0) = dhash_band($1, 0) or dhash_band(dhash, 1) = dhash_band($1, 1)
                    or dhash_band(dhash, 2) = dhash_band($1, 2) or dhash_band(dhash, 3) = dhash_band($1, 3))
                and bit_count((dhash # $1)::bit(64)) <= $2
                and status = any($3)
            order by bit_count((dhash # $1)::bit(64)), id
            limit $4"#,
            dhash_to_db(dhash),
            i64::from(NEAR_BITS),
            &Status::PUBLISHED[..] as &[Status],
            NEAR_LIMIT,
        )
        .fetch_all(&self.pool)
        .await?;
        rows.into_iter()
            .map(|row| {
                let entry = Entry::try_from(row)?;
                let distance = entry.dhash.map_or(u32::MAX, |d| d.distance(dhash));
                Ok(Near { entry, distance })
            })
            .collect()
    }
}
