//! Appeals: filed through a secret link, decided by staff. An upheld appeal revokes its entry.

use ostrakon_domain::{AppealProof, AppealStatus, ChangeOp, EntryKind, Status};
use serde_json::json;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::Store;
use crate::audit::append;
use crate::review::{change, set_status};

/// Most appeals one entry may have waiting, so nobody can fill the queue or the disk with them.
pub const OPEN_PER_ENTRY: i64 = 3;
/// Most open appeals the console lists at once.
pub const APPEALS_PAGE: i64 = 100;

#[derive(Debug, Clone)]
pub struct NewAppeal<'a> {
    pub entry: Uuid,
    pub account: Option<Uuid>,
    pub secret_hash: &'a [u8],
    pub proof: AppealProof,
    pub dns_token: Option<&'a str>,
    pub reason: &'a str,
}

/// An appeal with what it is about, as its appellant or staff see it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppealView {
    pub id: Uuid,
    pub entry_id: Uuid,
    pub kind: EntryKind,
    pub value: Option<String>,
    pub sha256: Option<Vec<u8>>,
    pub proof: AppealProof,
    pub dns_token: Option<String>,
    pub dns_verified: bool,
    pub reason: String,
    pub status: AppealStatus,
    pub reply: Option<String>,
    pub created_at: OffsetDateTime,
    pub decided_at: Option<OffsetDateTime>,
    pub has_image: bool,
}

#[derive(Debug, thiserror::Error)]
pub enum AppealError {
    #[error("That entry is not listed, so there is nothing to appeal.")]
    NotListed,
    #[error("This entry already has appeals waiting. We will answer those first.")]
    TooMany,
    #[error("That appeal was already decided.")]
    AlreadyDecided,
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

impl Store {
    /// Files an appeal against a published entry that has room for another. The entry is locked, so
    /// parallel requests cannot pass the limit together.
    pub async fn create_appeal(&self, a: NewAppeal<'_>) -> Result<Uuid, AppealError> {
        let mut tx = self.pool.begin().await?;
        sqlx::query_scalar!(
            "select id from entries where id = $1 and status = any($2) for update",
            a.entry,
            &Status::PUBLISHED[..] as &[Status]
        )
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(AppealError::NotListed)?;
        let open = sqlx::query_scalar!(
            r#"select count(*) as "n!" from appeals where entry_id = $1 and status = 'open'"#,
            a.entry
        )
        .fetch_one(&mut *tx)
        .await?;
        if open >= OPEN_PER_ENTRY {
            return Err(AppealError::TooMany);
        }
        let id = sqlx::query_scalar!(
            "insert into appeals (entry_id, account_id, secret_hash, proof, dns_token, reason)
            values ($1, $2, $3, $4, $5, $6) returning id",
            a.entry,
            a.account,
            a.secret_hash,
            a.proof as AppealProof,
            a.dns_token,
            a.reason
        )
        .fetch_one(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(id)
    }

    pub async fn appeal_by_secret(&self, secret_hash: &[u8]) -> Result<Option<AppealView>, sqlx::Error> {
        let id = sqlx::query_scalar!("select id from appeals where secret_hash = $1", secret_hash)
            .fetch_optional(&self.pool)
            .await?;
        match id {
            Some(id) => Ok(self.appeals(Some(id), None, false).await?.pop()),
            None => Ok(None),
        }
    }

    /// The appeals an account filed while signed in, newest first.
    pub async fn appeals_of(&self, account: Uuid) -> Result<Vec<AppealView>, sqlx::Error> {
        self.appeals(None, Some(account), false).await
    }

    /// Open appeals, oldest first: the target answer time runs from filing.
    pub async fn open_appeals(&self) -> Result<Vec<AppealView>, sqlx::Error> {
        self.appeals(None, None, true).await
    }

    async fn appeals(
        &self,
        id: Option<Uuid>,
        account: Option<Uuid>,
        open: bool,
    ) -> Result<Vec<AppealView>, sqlx::Error> {
        sqlx::query_as!(
            AppealView,
            r#"select a.id, a.entry_id, e.kind as "kind: EntryKind", e.value, e.sha256, a.proof as "proof: AppealProof",
                a.dns_token, a.dns_verified_at is not null as "dns_verified!", a.reason,
                a.status as "status: AppealStatus", a.reply, a.created_at, a.decided_at,
                exists (select 1 from evidence ev where ev.appeal_id = a.id) as "has_image!"
            from appeals a join entries e on e.id = a.entry_id
            where ($1::uuid is null or a.id = $1) and ($2::uuid is null or a.account_id = $2)
                and (not $3 or a.status = 'open')
            order by case when $3 then a.created_at end, a.created_at desc
            limit $4"#,
            id,
            account,
            open,
            APPEALS_PAGE
        )
        .fetch_all(&self.pool)
        .await
    }

    pub async fn mark_dns_verified(&self, appeal: Uuid) -> Result<(), sqlx::Error> {
        sqlx::query!("update appeals set dns_verified_at = coalesce(dns_verified_at, now()) where id = $1", appeal)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    /// Decides an open appeal. Upholding revokes the entry and sends a removal; either way its
    /// attached image is deleted. Returns the image's file for the caller to delete.
    pub async fn decide_appeal(
        &self,
        appeal: Uuid,
        staff: Uuid,
        uphold: bool,
        reply: &str,
    ) -> Result<Option<String>, AppealError> {
        let mut tx = self.pool.begin().await?;
        let entry = sqlx::query_scalar!(
            "update appeals set status = $2, reply = $3, decided_by = $4, decided_at = now()
            where id = $1 and status = 'open' returning entry_id",
            appeal,
            if uphold { AppealStatus::Upheld } else { AppealStatus::Denied } as AppealStatus,
            reply,
            staff
        )
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(AppealError::AlreadyDecided)?;
        if uphold {
            let was = sqlx::query_scalar!(
                r#"select status as "status: Status" from entries where id = $1 for update"#,
                entry
            )
            .fetch_one(&mut *tx)
            .await?;
            set_status(&mut tx, entry, Status::Revoked, None).await?;
            if was.is_published() {
                change(&mut tx, entry, ChangeOp::Remove).await?;
            }
        }
        let file = sqlx::query_scalar!("delete from evidence where appeal_id = $1 returning file_name", appeal)
            .fetch_optional(&mut *tx)
            .await?;
        let action = if uphold { "appeal.uphold" } else { "appeal.deny" };
        append(&mut tx, Some(staff), action, Some(&appeal.to_string()), json!({ "entry": entry.to_string() })).await?;
        tx.commit().await?;
        Ok(file)
    }

    /// Attaches an encrypted image to an appeal, kept like any review copy.
    pub async fn attach_appeal_image(&self, appeal: Uuid, e: &crate::NewEvidence) -> Result<(), sqlx::Error> {
        let delete_after = OffsetDateTime::now_utc() + time::Duration::hours(ostrakon_domain::intake::EVIDENCE_HOURS);
        sqlx::query!(
            "insert into evidence (entry_id, appeal_id, file_name, sealed_key, media_type, delete_after)
            select entry_id, id, $2, $3, $4, $5 from appeals where id = $1",
            appeal,
            e.file_name,
            e.sealed_key,
            e.media_type,
            delete_after
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn appeal_image(&self, appeal: Uuid) -> Result<Option<crate::EvidenceFile>, sqlx::Error> {
        sqlx::query_as!(
            crate::EvidenceFile,
            "select file_name, sealed_key, media_type from evidence where appeal_id = $1",
            appeal
        )
        .fetch_optional(&self.pool)
        .await
    }
}
