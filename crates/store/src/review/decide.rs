use ostrakon_domain::{ActorKind, Category, ChangeOp, EntryKind, Status, Verdict};
use serde_json::json;
use sqlx::PgConnection;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::Store;
use crate::audit::append;

/// What a reviewer decided about the item they hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    /// A scam in this category.
    Confirm(Category),
    Reject,
    /// Explicit content: the copy is deleted at once and the entry rejected.
    Explicit,
    /// Illegal content: the copy and the entry are deleted, and only an audit line without the
    /// hash remains.
    Illegal,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decided {
    /// The entry's new status, or `None` when it was deleted.
    pub status: Option<Status>,
    /// The review copy whose row is gone. The caller deletes the file.
    pub deleted_file: Option<String>,
}

#[derive(Debug, thiserror::Error)]
pub enum ReviewError {
    #[error("That item no longer exists.")]
    NotFound,
    #[error("Open the item first. Another reviewer may hold it.")]
    NotHeld,
    #[error("This item was already decided.")]
    AlreadyDecided,
    #[error("Images cannot be filed as adult bait.")]
    AdultBaitImage,
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

/// A recent decision for the review overview.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecentDecision {
    pub id: Uuid,
    pub kind: EntryKind,
    pub value: Option<String>,
    pub verdict: Verdict,
    pub created_at: OffsetDateTime,
}

impl Store {
    /// Applies a decision to an item the reviewer holds, with its decision row, the entry's new
    /// tier, the feed change and the audit line in one transaction.
    pub async fn decide(
        &self,
        entry: Uuid,
        actor: Uuid,
        actor_kind: ActorKind,
        decision: Decision,
    ) -> Result<Decided, ReviewError> {
        let mut tx = self.pool.begin().await?;
        let row = sqlx::query!(
            r#"select e.status as "status: Status", e.kind as "kind: EntryKind",
                exists (select 1 from claims c where c.entry_id = e.id and c.account_id = $2 and c.until > now())
                    as "held!",
                exists (select 1 from decisions d where d.entry_id = e.id and d.actor_id = $2) as "mine!"
            from entries e where e.id = $1 for update of e"#,
            entry,
            actor
        )
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(ReviewError::NotFound)?;
        if !row.held {
            return Err(ReviewError::NotHeld);
        }
        let second_look = row.status == Status::Confirmed && row.kind != EntryKind::Image;
        if row.mine || !(row.status == Status::Candidate || second_look) {
            return Err(ReviewError::AlreadyDecided);
        }
        // the copy goes on every decision, not only on a purge
        let deleted_file = delete_evidence(&mut tx, entry).await?;
        let status = match decision {
            Decision::Confirm(category) => {
                if row.kind == EntryKind::Image && !category.takes_images() {
                    return Err(ReviewError::AdultBaitImage);
                }
                record(&mut tx, entry, actor, actor_kind, Verdict::Confirm).await?;
                let status = earned(&mut tx, entry).await?.unwrap_or(row.status);
                set_status(&mut tx, entry, status, Some(category)).await?;
                if status.is_published() {
                    change(&mut tx, entry, ChangeOp::Upsert).await?;
                }
                Some(status)
            }
            Decision::Reject | Decision::Explicit => {
                let verdict = if decision == Decision::Reject { Verdict::Reject } else { Verdict::Purge };
                record(&mut tx, entry, actor, actor_kind, verdict).await?;
                set_status(&mut tx, entry, Status::Rejected, None).await?;
                if row.status.is_published() {
                    change(&mut tx, entry, ChangeOp::Remove).await?;
                }
                Some(Status::Rejected)
            }
            Decision::Illegal => {
                sqlx::query!("delete from entries where id = $1", entry).execute(&mut *tx).await?;
                None
            }
        };
        let (action, target, detail) = match (decision, status) {
            (Decision::Illegal, _) => ("entry.illegal", None, json!({ "kind": row.kind })),
            (Decision::Confirm(c), Some(s)) => ("entry.confirm", Some(entry), json!({ "category": c, "status": s })),
            (Decision::Explicit, _) => ("entry.explicit", Some(entry), json!({})),
            _ => ("entry.reject", Some(entry), json!({})),
        };
        let target = target.map(|id| id.to_string());
        append(&mut tx, Some(actor), action, target.as_deref(), detail).await?;
        sqlx::query!("delete from claims where entry_id = $1", entry).execute(&mut *tx).await?;
        tx.commit().await?;
        Ok(Decided { status, deleted_file })
    }

    pub async fn recent_decisions(&self) -> Result<Vec<RecentDecision>, sqlx::Error> {
        sqlx::query_as!(
            RecentDecision,
            r#"select d.id, e.kind as "kind: EntryKind", e.value, d.verdict as "verdict: Verdict", d.created_at
            from decisions d join entries e on e.id = d.entry_id
            order by d.created_at desc limit 10"#
        )
        .fetch_all(&self.pool)
        .await
    }
}

async fn record(
    conn: &mut PgConnection,
    entry: Uuid,
    actor: Uuid,
    kind: ActorKind,
    verdict: Verdict,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "insert into decisions (entry_id, actor_id, actor_kind, verdict) values ($1, $2, $3, $4)",
        entry,
        actor,
        kind as ActorKind,
        verdict as Verdict
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// The tier an entry has earned from distinct human approvals and independent import sources.
pub(crate) async fn earned(conn: &mut PgConnection, entry: Uuid) -> Result<Option<Status>, sqlx::Error> {
    let row = sqlx::query!(
        r#"select
            (select count(distinct actor_id) from decisions
                where entry_id = $1 and verdict = 'confirm' and actor_kind = 'human') as "approvals!",
            exists (select 1 from import_listings l join import_sources s on s.id = l.source_id
                where l.entry_id = $1 and s.independent) as "independent!""#,
        entry
    )
    .fetch_one(conn)
    .await?;
    Ok(Status::earned(u32::try_from(row.approvals).unwrap_or(u32::MAX), row.independent))
}

pub(crate) async fn set_status(
    conn: &mut PgConnection,
    entry: Uuid,
    status: Status,
    category: Option<Category>,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "update entries set status = $2, category = coalesce($3, category), status_changed_at = now(), updated_at = now()
        where id = $1",
        entry,
        status as Status,
        category as Option<Category>
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Queues a feed change. The publisher gives it its sequence number.
pub(crate) async fn change(conn: &mut PgConnection, entry: Uuid, op: ChangeOp) -> Result<(), sqlx::Error> {
    sqlx::query!("insert into changes (entry_id, op) values ($1, $2)", entry, op as ChangeOp).execute(conn).await?;
    Ok(())
}

/// Deletes the review copy's row and returns its file name.
pub(crate) async fn delete_evidence(conn: &mut PgConnection, entry: Uuid) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar!("delete from evidence where entry_id = $1 and appeal_id is null returning file_name", entry)
        .fetch_optional(conn)
        .await
}
