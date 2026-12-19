//! Everything that arrives from outside becomes a candidate here, or is refused.

use ostrakon_domain::appeal::RELIST_AFTER;
use ostrakon_domain::intake::{EVIDENCE_HOURS, Refusal};
use ostrakon_domain::{Category, Domain, Status, Subject};
use sqlx::PgConnection;
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

use crate::Store;
use crate::entries::upsert;

/// Who sent a submission.
#[derive(Debug, Clone, Copy)]
pub enum Source<'a> {
    Key(Uuid),
    Import(&'a str),
}

/// An encrypted review copy, already written to the evidence directory.
#[derive(Debug, Clone)]
pub struct NewEvidence {
    pub file_name: String,
    pub sealed_key: Vec<u8>,
    pub media_type: &'static str,
    pub text_read: Option<String>,
    pub qr_target: Option<String>,
}

#[derive(Debug)]
pub struct Submission<'a> {
    pub subject: &'a Subject,
    pub category: Category,
    pub source: Source<'a>,
    pub evidence: Option<NewEvidence>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Submitted {
    pub entry_id: Uuid,
    pub created: bool,
    pub status: Status,
    /// False when the copy was not needed: the entry already had one, or is no longer a candidate.
    /// The caller then deletes the file it wrote.
    pub evidence_kept: bool,
}

#[derive(Debug, thiserror::Error)]
pub enum IntakeError {
    #[error(transparent)]
    Refused(#[from] Refusal),
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

impl Store {
    /// Applies the intake rules and files the submission, all in one transaction: never-listed and
    /// shared hosts are refused, an entry revoked in the last 90 days stays revoked, duplicates merge.
    /// A revoked or expired entry seen again goes back to the queue; a rejected one stays rejected.
    pub async fn submit(&self, s: Submission<'_>) -> Result<Submitted, IntakeError> {
        let mut tx = self.pool.begin().await?;
        let shared = check_hosts(&mut tx, s.subject).await?;
        // on a shared host the query can be the page, so the entry keeps it
        let subject = match s.subject {
            Subject::Url(u) if shared => Subject::Url(u.clone().keeping_query()),
            other => other.clone(),
        };
        if matches!(subject, Subject::Image(_)) && !s.category.takes_images() {
            return Err(Refusal::AdultBaitImage.into());
        }
        let entry = upsert(&mut tx, &subject, s.category).await?;
        let mut status = entry.status;
        if !entry.created
            && status == Status::Revoked
            && OffsetDateTime::now_utc() - entry.status_changed_at < RELIST_AFTER
        {
            return Err(Refusal::RecentlyRevoked.into());
        }
        if matches!(status, Status::Revoked | Status::Expired) {
            sqlx::query!(
                "update entries set status = 'candidate', status_changed_at = now(), reopened_at = now() where id = $1",
                entry.id
            )
            .execute(&mut *tx)
            .await?;
            status = Status::Candidate;
        }
        let (key, import) = match s.source {
            Source::Key(id) => (Some(id), None),
            Source::Import(name) => (None, Some(name)),
        };
        sqlx::query!(
            "insert into submissions (entry_id, api_key_id, import_source_id) values ($1, $2, $3)",
            entry.id,
            key,
            import
        )
        .execute(&mut *tx)
        .await?;
        let evidence_kept = match s.evidence {
            Some(e) if status == Status::Candidate => keep_evidence(&mut tx, entry.id, &e).await?,
            _ => false,
        };
        tx.commit().await?;
        Ok(Submitted { entry_id: entry.id, created: entry.created, status, evidence_kept })
    }

    /// Whether a domain or link may be listed at all, for showing a reason before anything is sent.
    pub async fn refusal_for(&self, subject: &Subject) -> Result<Option<Refusal>, sqlx::Error> {
        let mut conn = self.pool.acquire().await?;
        match check_hosts(&mut conn, subject).await {
            Ok(_) => Ok(None),
            Err(IntakeError::Refused(r)) => Ok(Some(r)),
            Err(IntakeError::Database(e)) => Err(e),
        }
    }
}

/// A domain is refused on or under a never-list domain or a shared host. A link is refused on or
/// under a never-list domain unless its host is a shared host. Says whether the host is shared.
pub(crate) async fn check_hosts(conn: &mut PgConnection, subject: &Subject) -> Result<bool, IntakeError> {
    let host: &Domain = match subject {
        Subject::Domain(d) => d,
        Subject::Url(u) => u.host(),
        Subject::Image(_) => return Ok(false),
    };
    let keys: Vec<&str> = host.lookup_keys().collect();
    let row = sqlx::query!(
        r#"select exists (select 1 from never_list where domain = any($1)) as "never!",
            exists (select 1 from shared_hosts where host = any($1)) as "shared!""#,
        &keys as &[&str]
    )
    .fetch_one(conn)
    .await?;
    match (subject, row.never, row.shared) {
        (Subject::Domain(_), _, true) => Err(Refusal::SharedHost.into()),
        (Subject::Domain(_) | Subject::Url(_), true, false) => Err(Refusal::NeverListed.into()),
        _ => Ok(row.shared),
    }
}

async fn keep_evidence(conn: &mut PgConnection, entry: Uuid, e: &NewEvidence) -> Result<bool, sqlx::Error> {
    let delete_after = OffsetDateTime::now_utc() + Duration::hours(EVIDENCE_HOURS);
    let inserted = sqlx::query!(
        "insert into evidence (entry_id, file_name, sealed_key, media_type, text_read, qr_target, delete_after)
        values ($1, $2, $3, $4, $5, $6, $7)
        on conflict (entry_id) where appeal_id is null do nothing",
        entry,
        e.file_name,
        e.sealed_key,
        e.media_type,
        e.text_read,
        e.qr_target,
        delete_after,
    )
    .execute(conn)
    .await?;
    Ok(inserted.rows_affected() == 1)
}
