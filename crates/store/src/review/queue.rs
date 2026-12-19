use ostrakon_domain::intake::CLAIM_MINUTES;
use ostrakon_domain::{Category, EntryKind, Status};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::Store;

/// Most items the queue lists at once.
pub const QUEUE_PAGE: i64 = 50;

/// One item waiting for a decision. A second look is a confirmed domain or link that one other
/// reviewer approved: a second approval makes it verified.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueueItem {
    pub id: Uuid,
    pub kind: EntryKind,
    pub value: Option<String>,
    pub sha256: Option<Vec<u8>>,
    pub dhash: Option<i64>,
    pub category: Category,
    pub status: Status,
    pub first_seen: OffsetDateTime,
    pub delete_after: Option<OffsetDateTime>,
    pub text_read: Option<String>,
    pub qr_target: Option<String>,
    /// The submitting key's name, or the import source.
    pub sent_by: String,
    /// Held by another reviewer right now.
    pub held: bool,
}

/// The encrypted review copy of an image.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvidenceFile {
    pub file_name: String,
    pub sealed_key: Vec<u8>,
    pub media_type: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewStats {
    pub waiting: i64,
    pub deleting_within_a_day: i64,
    pub open_appeals: i64,
    /// Decisions per day for the last 30 days, oldest first, today last.
    pub decisions: Vec<i64>,
}

impl Store {
    /// Candidates first, those whose image copy is deleted soonest at the top; then second looks
    /// this reviewer did not confirm. Imported entries nobody has sent wait outside the queue, and an
    /// image whose copy is gone waits until it is sent again.
    pub async fn queue(&self, me: Uuid) -> Result<Vec<QueueItem>, sqlx::Error> {
        sqlx::query_as!(
            QueueItem,
            r#"select e.id, e.kind as "kind: EntryKind", e.value, e.sha256, e.dhash,
                e.category as "category: Category", e.status as "status: Status", e.first_seen,
                ev.delete_after as "delete_after?", ev.text_read as "text_read?", ev.qr_target as "qr_target?",
                coalesce(sub.sent_by, 'a deleted key') as "sent_by!",
                exists (select 1 from claims c where c.entry_id = e.id and c.until > now() and c.account_id <> $1)
                    as "held!"
            from entries e
            left join evidence ev on ev.entry_id = e.id and ev.appeal_id is null
            left join lateral (
                select coalesce(k.name, 'Imported from ' || i.name) as sent_by
                from submissions s
                left join api_keys k on k.id = s.api_key_id
                left join import_sources i on i.id = s.import_source_id
                where s.entry_id = e.id
                order by (s.import_source_id is null) desc, s.created_at desc
                limit 1
            ) sub on true
            where (
                e.status = 'candidate'
                and (e.kind <> 'image' or ev.id is not null)
                and exists (select 1 from submissions s where s.entry_id = e.id and s.import_source_id is null)
            ) or (
                e.status = 'confirmed' and e.kind <> 'image'
                and not exists (select 1 from decisions d where d.entry_id = e.id and d.actor_id = $1
                    and d.created_at > coalesce(e.reopened_at, '-infinity'))
            )
            order by e.status = 'confirmed', ev.delete_after nulls last, e.first_seen
            limit $2"#,
            me,
            QUEUE_PAGE
        )
        .fetch_all(&self.pool)
        .await
    }

    /// Holds an item for this reviewer for a few minutes. False when another reviewer holds it, or
    /// there is nothing to review under that id.
    pub async fn claim(&self, entry: Uuid, me: Uuid) -> Result<bool, sqlx::Error> {
        let held = sqlx::query!(
            "insert into claims (entry_id, account_id, until)
            select id, $2, now() + make_interval(mins => $3) from entries
            where id = $1 and status in ('candidate', 'confirmed')
            on conflict (entry_id) do update set account_id = excluded.account_id, until = excluded.until
            where claims.until < now() or claims.account_id = excluded.account_id",
            entry,
            me,
            i32::try_from(CLAIM_MINUTES).unwrap_or(i32::MAX)
        )
        .execute(&self.pool)
        .await?;
        Ok(held.rows_affected() == 1)
    }

    pub async fn evidence_of(&self, entry: Uuid) -> Result<Option<EvidenceFile>, sqlx::Error> {
        sqlx::query_as!(
            EvidenceFile,
            "select file_name, sealed_key, media_type from evidence where entry_id = $1 and appeal_id is null",
            entry
        )
        .fetch_optional(&self.pool)
        .await
    }

    pub async fn review_stats(&self) -> Result<ReviewStats, sqlx::Error> {
        let row = sqlx::query!(
            r#"select
                (select count(*) from entries e
                    left join evidence ev on ev.entry_id = e.id and ev.appeal_id is null
                    where e.status = 'candidate' and (e.kind <> 'image' or ev.id is not null)
                    and exists (select 1 from submissions s where s.entry_id = e.id and s.import_source_id is null)
                ) as "waiting!",
                (select count(*) from evidence ev join entries e on e.id = ev.entry_id
                    where ev.appeal_id is null and e.status = 'candidate' and ev.delete_after < now() + interval '1 day'
                ) as "deleting!",
                (select count(*) from appeals where status = 'open') as "appeals!",
                (select array_agg(coalesce(n, 0) order by day) from (
                    select day, (select count(*) from decisions d where d.created_at::date = day) as n
                    from generate_series(current_date - 29, current_date, interval '1 day') as g(day)
                ) per_day) as "decisions!""#
        )
        .fetch_one(&self.pool)
        .await?;
        Ok(ReviewStats {
            waiting: row.waiting,
            deleting_within_a_day: row.deleting,
            open_appeals: row.appeals,
            decisions: row.decisions,
        })
    }
}
