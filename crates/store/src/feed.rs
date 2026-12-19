//! The feed's sequence: one publisher numbers changes in the order it sees them committed.

use ostrakon_domain::{Category, ChangeOp, EntryKind, Status};
use serde_json::Value;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::entries::EntryRow;
use crate::{Entry, Store};

/// Most changes numbered in one round, and most returned by one read.
pub const FEED_PAGE: i64 = 1000;
/// Advisory lock id held while publishing, so only one publisher numbers at a time.
const PUBLISHER_LOCK: i64 = 0x6f73_7472_6b6e;
/// Snapshots kept; a consumer older than the oldest one reloads.
pub const SNAPSHOTS_KEPT: i64 = 24;

/// A change waiting for its number, with its entry as it is now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pending {
    pub id: i64,
    pub op: ChangeOp,
    pub entry: Entry,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    pub id: Uuid,
    pub seq: i64,
    pub file_name: String,
    pub sha256: Vec<u8>,
    pub bytes: i64,
    pub entries: i64,
    pub created_at: OffsetDateTime,
}

impl Store {
    /// Numbers waiting changes in id order and stores each line `render` writes for it, then wakes
    /// the push streams. Returns the latest number, or `None` when another publisher holds the lock.
    pub async fn publish_pending(&self, render: impl Fn(i64, &Pending) -> Value) -> Result<Option<i64>, sqlx::Error> {
        let mut tx = self.pool.begin().await?;
        let locked = sqlx::query_scalar!(r#"select pg_try_advisory_xact_lock($1) as "locked!""#, PUBLISHER_LOCK)
            .fetch_one(&mut *tx)
            .await?;
        if !locked {
            return Ok(None);
        }
        let rows = sqlx::query!(
            r#"select c.id as change_id, c.op as "op: ChangeOp", e.id, e.kind as "kind: EntryKind", e.value, e.sha256,
                e.dhash, e.category as "category: Category", e.status as "status: Status", e.first_seen, e.last_seen
            from changes c join entries e on e.id = c.entry_id
            where c.seq is null order by c.id limit $1"#,
            FEED_PAGE
        )
        .fetch_all(&mut *tx)
        .await?;
        let mut seq: i64 =
            sqlx::query_scalar!(r#"select coalesce(max(seq), 0) as "seq!" from changes"#).fetch_one(&mut *tx).await?;
        let (mut ids, mut seqs, mut lines) = (Vec::new(), Vec::new(), Vec::new());
        for r in rows {
            let entry = Entry::try_from(EntryRow {
                id: r.id,
                kind: r.kind,
                value: r.value,
                sha256: r.sha256,
                dhash: r.dhash,
                category: r.category,
                status: r.status,
                first_seen: r.first_seen,
                last_seen: r.last_seen,
            })?;
            seq += 1;
            let pending = Pending { id: r.change_id, op: r.op, entry };
            lines.push(render(seq, &pending));
            ids.push(pending.id);
            seqs.push(seq);
        }
        if !ids.is_empty() {
            sqlx::query!(
                "update changes c set seq = u.seq, line = u.line, published_at = now()
                from unnest($1::bigint[], $2::bigint[], $3::jsonb[]) as u(id, seq, line) where c.id = u.id",
                &ids,
                &seqs,
                &lines
            )
            .execute(&mut *tx)
            .await?;
            sqlx::query!("select pg_notify('feed', $1)", seq.to_string()).execute(&mut *tx).await?;
        }
        tx.commit().await?;
        Ok(Some(seq))
    }

    /// A connection that hears the publisher's `feed` notifications.
    pub async fn feed_listener(&self) -> Result<sqlx::postgres::PgListener, sqlx::Error> {
        let mut listener = sqlx::postgres::PgListener::connect_with(&self.pool).await?;
        listener.listen("feed").await?;
        Ok(listener)
    }

    /// The latest published number and when it went out.
    pub async fn feed_head(&self) -> Result<(i64, Option<OffsetDateTime>), sqlx::Error> {
        let row = sqlx::query!(
            r#"select coalesce(max(seq), 0) as "seq!", max(published_at) as published_at from changes where seq is not null"#
        )
        .fetch_one(&self.pool)
        .await?;
        Ok((row.seq, row.published_at))
    }

    /// Published lines after `after`, in order, at most `FEED_PAGE`.
    pub async fn changes_after(&self, after: i64) -> Result<Vec<(i64, Value)>, sqlx::Error> {
        let rows = sqlx::query!(
            r#"select seq as "seq!", line as "line!" from changes where seq > $1 order by seq limit $2"#,
            after,
            FEED_PAGE
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(rows.into_iter().map(|r| (r.seq, r.line)).collect())
    }

    /// Calls `write` for every published entry as of one consistent moment, and returns the feed
    /// number that moment covers and how many entries there were.
    pub async fn snapshot(
        &self,
        mut write: impl FnMut(&Entry) -> std::io::Result<()>,
    ) -> Result<(i64, i64), sqlx::Error> {
        let mut tx = self.pool.begin().await?;
        sqlx::query!("set transaction isolation level repeatable read, read only").execute(&mut *tx).await?;
        let seq =
            sqlx::query_scalar!(r#"select coalesce(max(seq), 0) as "seq!" from changes"#).fetch_one(&mut *tx).await?;
        let mut after = Uuid::nil();
        let mut count = 0;
        loop {
            let page = sqlx::query_as!(
                EntryRow,
                r#"select id, kind as "kind: EntryKind", value, sha256, dhash, category as "category: Category",
                    status as "status: Status", first_seen, last_seen
                from entries where status = any($1) and id > $2 order by id limit 5000"#,
                &Status::PUBLISHED[..] as &[Status],
                after
            )
            .fetch_all(&mut *tx)
            .await?;
            let Some(last) = page.last() else { break };
            after = last.id;
            for row in page {
                write(&Entry::try_from(row)?).map_err(sqlx::Error::Io)?;
                count += 1;
            }
        }
        tx.commit().await?;
        Ok((seq, count))
    }

    pub async fn add_snapshot(
        &self,
        seq: i64,
        file_name: &str,
        sha256: &[u8],
        bytes: i64,
        entries: i64,
    ) -> Result<(), sqlx::Error> {
        sqlx::query!(
            "insert into snapshots (seq, file_name, sha256, bytes, entries) values ($1, $2, $3, $4, $5)",
            seq,
            file_name,
            sha256,
            bytes,
            entries
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    /// The kept snapshots, newest first.
    pub async fn snapshots(&self) -> Result<Vec<Snapshot>, sqlx::Error> {
        sqlx::query_as!(Snapshot, "select * from snapshots order by seq desc, created_at desc limit $1", SNAPSHOTS_KEPT)
            .fetch_all(&self.pool)
            .await
    }

    /// Forgets snapshots past the newest `SNAPSHOTS_KEPT` and returns their files for deleting.
    pub async fn prune_snapshots(&self) -> Result<Vec<String>, sqlx::Error> {
        sqlx::query_scalar!(
            "delete from snapshots where id not in (select id from snapshots order by seq desc, created_at desc limit $1)
            returning file_name",
            SNAPSHOTS_KEPT
        )
        .fetch_all(&self.pool)
        .await
    }
}
