use ostrakon_domain::{Category, EntryKind, Status, Subject};
use sqlx::PgConnection;
use time::OffsetDateTime;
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

/// An entry just inserted or merged into, with the state it was in.
pub(crate) struct Upserted {
    pub id: Uuid,
    pub created: bool,
    pub status: Status,
    pub status_changed_at: OffsetDateTime,
}

impl Store {
    /// Adds a candidate, or merges into the existing entry with the same value or file hash by
    /// moving its last sighting to now. Safe to run twice at once: one row results. Intake rules are
    /// not applied here: use `submit` for anything that arrives from outside.
    pub async fn insert_candidate(&self, subject: &Subject, category: Category) -> Result<Added, sqlx::Error> {
        let mut conn = self.pool.acquire().await?;
        let row = upsert(&mut conn, subject, category).await?;
        Ok(Added { id: row.id, created: row.created })
    }
}

/// xmax is 0 only on a row the statement inserted, not on one it updated.
pub(crate) async fn upsert(
    conn: &mut PgConnection,
    subject: &Subject,
    category: Category,
) -> Result<Upserted, sqlx::Error> {
    match subject {
        Subject::Domain(_) | Subject::Url(_) => {
            sqlx::query_as!(
                Upserted,
                r#"insert into entries (kind, value, category) values ($1, $2, $3)
                on conflict (kind, value) where value is not null
                do update set last_seen = greatest(entries.last_seen, now()), updated_at = now()
                returning id, xmax = 0 as "created!", status as "status: Status", status_changed_at"#,
                subject.kind() as EntryKind,
                subject.value(),
                category as Category,
            )
            .fetch_one(conn)
            .await
        }
        Subject::Image(hashes) => {
            sqlx::query_as!(
                Upserted,
                r#"insert into entries (kind, sha256, dhash, category) values ($1, $2, $3, $4)
                on conflict (sha256) where sha256 is not null
                do update set last_seen = greatest(entries.last_seen, now()), updated_at = now()
                returning id, xmax = 0 as "created!", status as "status: Status", status_changed_at"#,
                subject.kind() as EntryKind,
                &hashes.sha256.0[..],
                hashes.dhash.map(dhash_to_db),
                category as Category,
            )
            .fetch_one(conn)
            .await
        }
    }
}
