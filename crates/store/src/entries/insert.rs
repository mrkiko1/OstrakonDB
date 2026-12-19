use ostrakon_domain::{Category, EntryKind, Subject};
use uuid::Uuid;

use super::dhash_to_db;
use crate::Store;

/// The entry a submission landed on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Added {
    pub id: Uuid,
    /// False when it merged into an entry that already existed.
    pub created: bool,
}

impl Store {
    /// Adds a candidate, or merges into the existing entry with the same value or file hash by
    /// moving its last sighting to now. Safe to run twice at once: one row results. The intake
    /// rules (never-list, recently revoked) are not applied here.
    pub async fn insert_candidate(&self, subject: &Subject, category: Category) -> Result<Added, sqlx::Error> {
        // xmax is 0 only on a row this statement inserted, not on one it updated
        match subject {
            Subject::Domain(_) | Subject::Url(_) => sqlx::query!(
                r#"insert into entries (kind, value, category) values ($1, $2, $3)
                    on conflict (kind, value) where value is not null
                    do update set last_seen = greatest(entries.last_seen, now()), updated_at = now()
                    returning id, xmax = 0 as "created!""#,
                subject.kind() as EntryKind,
                subject.value(),
                category as Category,
            )
            .fetch_one(&self.pool)
            .await
            .map(|r| Added { id: r.id, created: r.created }),
            Subject::Image(hashes) => sqlx::query!(
                r#"insert into entries (kind, sha256, dhash, category) values ($1, $2, $3, $4)
                    on conflict (sha256) where sha256 is not null
                    do update set last_seen = greatest(entries.last_seen, now()), updated_at = now()
                    returning id, xmax = 0 as "created!""#,
                subject.kind() as EntryKind,
                &hashes.sha256.0[..],
                hashes.dhash.map(dhash_to_db),
                category as Category,
            )
            .fetch_one(&self.pool)
            .await
            .map(|r| Added { id: r.id, created: r.created }),
        }
    }
}
