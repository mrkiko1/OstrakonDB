//! What staff and the public site need beyond lookups: one entry, a search, counts, revoking.

use ostrakon_domain::{Category, ChangeOp, EntryKind, Status};
use serde_json::json;
use uuid::Uuid;

use super::{Entry, EntryRow};
use crate::Store;
use crate::audit::append;
use crate::review::{change, set_status};

/// Published entries by kind, for the home page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Counts {
    pub domains: i64,
    pub urls: i64,
    pub images: i64,
}

impl Store {
    pub async fn entry(&self, id: Uuid) -> Result<Option<Entry>, sqlx::Error> {
        sqlx::query_as!(
            EntryRow,
            r#"select id, kind as "kind: EntryKind", value, sha256, dhash, category as "category: Category",
                status as "status: Status", first_seen, last_seen
            from entries where id = $1"#,
            id
        )
        .fetch_optional(&self.pool)
        .await?
        .map(Entry::try_from)
        .transpose()
    }

    /// Entries whose value starts with `prefix`, or whose file hash is `sha256`, any status, at most 50.
    pub async fn search_entries(&self, prefix: &str, sha256: Option<&[u8]>) -> Result<Vec<Entry>, sqlx::Error> {
        let rows = sqlx::query_as!(
            EntryRow,
            r#"select id, kind as "kind: EntryKind", value, sha256, dhash, category as "category: Category",
                status as "status: Status", first_seen, last_seen
            from entries where starts_with(value, $1) or sha256 = $2
            order by updated_at desc limit 50"#,
            prefix,
            sha256
        )
        .fetch_all(&self.pool)
        .await?;
        rows.into_iter().map(Entry::try_from).collect()
    }

    pub async fn counts(&self) -> Result<Counts, sqlx::Error> {
        let row = sqlx::query!(
            r#"select count(*) filter (where kind = 'domain') as "domains!", count(*) filter (where kind = 'url') as "urls!",
                count(*) filter (where kind = 'image') as "images!"
            from entries where status = any($1)"#,
            &Status::PUBLISHED[..] as &[Status]
        )
        .fetch_one(&self.pool)
        .await?;
        Ok(Counts { domains: row.domains, urls: row.urls, images: row.images })
    }

    /// Withdraws a published entry by an admin's hand and sends the removal. False when it was not
    /// published.
    pub async fn revoke(&self, entry: Uuid, by: Uuid, reason: &str) -> Result<bool, sqlx::Error> {
        let mut tx = self.pool.begin().await?;
        let status =
            sqlx::query_scalar!(r#"select status as "status: Status" from entries where id = $1 for update"#, entry)
                .fetch_optional(&mut *tx)
                .await?;
        if !status.is_some_and(Status::is_published) {
            return Ok(false);
        }
        set_status(&mut tx, entry, Status::Revoked, None).await?;
        change(&mut tx, entry, ChangeOp::Remove).await?;
        append(&mut tx, Some(by), "entry.revoke", Some(&entry.to_string()), json!({ "reason": reason })).await?;
        tx.commit().await?;
        Ok(true)
    }

    /// Notes that a submitter's key saw a published entry today, which renews it.
    pub async fn record_sighting(&self, entry: Uuid, key: Uuid) -> Result<bool, sqlx::Error> {
        let mut tx = self.pool.begin().await?;
        let renewed = sqlx::query!(
            "update entries set last_seen = greatest(last_seen, now()), updated_at = now() where id = $1 and status = any($2)",
            entry,
            &Status::PUBLISHED[..] as &[Status]
        )
        .execute(&mut *tx)
        .await?;
        if renewed.rows_affected() == 0 {
            return Ok(false);
        }
        sqlx::query!(
            "insert into sightings (entry_id, api_key_id, day) values ($1, $2, current_date) on conflict do nothing",
            entry,
            key
        )
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(true)
    }
}
