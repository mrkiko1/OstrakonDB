//! What the worker clears on a timer: stale entries, review copies past their deadline, and spent
//! sessions, links and holds.

use ostrakon_domain::account::SessionScope;
use ostrakon_domain::{ChangeOp, EntryKind, Status};
use time::OffsetDateTime;

use crate::Store;
use crate::review::change;

impl Store {
    /// Expires published entries unseen for longer than their kind's lifetime, with a removal each.
    pub async fn expire_stale(&self) -> Result<u64, sqlx::Error> {
        let mut tx = self.pool.begin().await?;
        let mut expired = 0;
        for &kind in EntryKind::ALL {
            let cutoff = OffsetDateTime::now_utc() - kind.lifetime();
            let ids = sqlx::query_scalar!(
                "update entries set status = 'expired', status_changed_at = now(), updated_at = now()
                where kind = $1 and status = any($2) and last_seen < $3 returning id",
                kind as EntryKind,
                &Status::PUBLISHED[..] as &[Status],
                cutoff
            )
            .fetch_all(&mut *tx)
            .await?;
            for id in &ids {
                change(&mut tx, *id, ChangeOp::Remove).await?;
            }
            expired += ids.len() as u64;
        }
        tx.commit().await?;
        Ok(expired)
    }

    /// Tells consumers about renewals: they expire entries by the date they were given, so a
    /// published entry seen a week past what they heard is sent again.
    pub async fn announce_renewals(&self) -> Result<u64, sqlx::Error> {
        let mut tx = self.pool.begin().await?;
        let ids = sqlx::query_scalar!(
            "update entries set announced_seen = last_seen
            where status = any($1) and last_seen > announced_seen + interval '7 days' returning id",
            &Status::PUBLISHED[..] as &[Status]
        )
        .fetch_all(&mut *tx)
        .await?;
        for id in &ids {
            change(&mut tx, *id, ChangeOp::Upsert).await?;
        }
        tx.commit().await?;
        Ok(ids.len() as u64)
    }

    /// Deletes the rows of review copies past their deadline and returns their files for deleting.
    pub async fn take_due_evidence(&self) -> Result<Vec<String>, sqlx::Error> {
        sqlx::query_scalar!("delete from evidence where delete_after < now() returning file_name")
            .fetch_all(&self.pool)
            .await
    }

    /// Review copies whose deadline is within the next `hours`, for the alert.
    pub async fn evidence_due_within(&self, hours: i32) -> Result<i64, sqlx::Error> {
        sqlx::query_scalar!(
            r#"select count(*) as "n!" from evidence where delete_after < now() + make_interval(hours => $1)"#,
            hours
        )
        .fetch_one(&self.pool)
        .await
    }

    /// Every file name the evidence table points at, for finding files left behind by a crash.
    pub async fn evidence_files(&self) -> Result<Vec<String>, sqlx::Error> {
        sqlx::query_scalar!("select file_name from evidence").fetch_all(&self.pool).await
    }

    /// Deletes spent sessions, links, Discord states and holds.
    pub async fn prune_spent(&self) -> Result<(), sqlx::Error> {
        let site = OffsetDateTime::now_utc() - SessionScope::Site.idle();
        let staff = OffsetDateTime::now_utc() - SessionScope::Staff.idle();
        sqlx::query!(
            "delete from sessions where (scope = 'site' and last_seen_at < $1) or (scope = 'staff' and last_seen_at < $2)",
            site,
            staff
        )
        .execute(&self.pool)
        .await?;
        let site_max = OffsetDateTime::now_utc() - SessionScope::Site.lifetime();
        let staff_max = OffsetDateTime::now_utc() - SessionScope::Staff.lifetime();
        sqlx::query!(
            "delete from sessions where (scope = 'site' and created_at < $1) or (scope = 'staff' and created_at < $2)",
            site_max,
            staff_max
        )
        .execute(&self.pool)
        .await?;
        sqlx::query!("delete from email_tokens where expires_at < now()").execute(&self.pool).await?;
        sqlx::query!("delete from oauth_states where expires_at < now()").execute(&self.pool).await?;
        sqlx::query!("delete from claims where until < now()").execute(&self.pool).await?;
        Ok(())
    }
}
