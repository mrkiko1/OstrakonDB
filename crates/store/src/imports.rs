//! Outside lists. Their domains wait as dormant candidates; an independent list that still names a
//! confirmed entry makes it verified, and any list that still names an entry renews it.

use ostrakon_domain::{Category, ChangeOp, Domain, ImportFilter, Status, Subject};
use time::OffsetDateTime;

use crate::intake::{IntakeError, check_hosts};
use crate::review::{change, earned, set_status};
use crate::{Store, entries::upsert};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportSource {
    pub id: String,
    pub name: String,
    pub url: String,
    pub independent: bool,
    pub filter: ImportFilter,
    pub category: Category,
    pub etag: Option<String>,
    pub last_ok_at: Option<OffsetDateTime>,
}

/// What one run did.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ImportCount {
    pub listed: u32,
    pub new: u32,
    pub refused: u32,
    pub verified: u32,
}

impl Store {
    pub async fn import_sources(&self) -> Result<Vec<ImportSource>, sqlx::Error> {
        sqlx::query_as!(
            ImportSource,
            r#"select id, name, url, independent, filter as "filter: ImportFilter", category as "category: Category",
                etag, last_ok_at
            from import_sources where enabled order by id"#
        )
        .fetch_all(&self.pool)
        .await
    }

    /// Files one run's domains in one transaction. Only a new entry gets a submission row, so a list
    /// that repeats daily adds nothing but its renewals.
    pub async fn import_domains(&self, source: &ImportSource, domains: &[Domain]) -> Result<ImportCount, sqlx::Error> {
        let mut tx = self.pool.begin().await?;
        let mut count = ImportCount::default();
        for domain in domains {
            let subject = Subject::Domain(domain.clone());
            match check_hosts(&mut tx, &subject).await {
                Err(IntakeError::Refused(_)) => {
                    count.refused += 1;
                    continue;
                }
                Err(IntakeError::Database(e)) => return Err(e),
                Ok(_) => {}
            }
            let entry = upsert(&mut tx, &subject, source.category).await?;
            count.listed += 1;
            if entry.created {
                count.new += 1;
                sqlx::query!(
                    "insert into submissions (entry_id, import_source_id) values ($1, $2)",
                    entry.id,
                    source.id
                )
                .execute(&mut *tx)
                .await?;
            }
            sqlx::query!(
                "insert into import_listings (source_id, entry_id, last_listed_at) values ($1, $2, now())
                on conflict (source_id, entry_id) do update set last_listed_at = now()",
                source.id,
                entry.id
            )
            .execute(&mut *tx)
            .await?;
            if source.independent
                && entry.status == Status::Confirmed
                && earned(&mut tx, entry.id).await? == Some(Status::Verified)
            {
                set_status(&mut tx, entry.id, Status::Verified, None).await?;
                change(&mut tx, entry.id, ChangeOp::Upsert).await?;
                count.verified += 1;
            }
        }
        tx.commit().await?;
        Ok(count)
    }

    /// A list that has not changed still names what it named, so those entries count as seen today.
    pub async fn renew_listings(&self, source: &str) -> Result<u64, sqlx::Error> {
        let mut tx = self.pool.begin().await?;
        let renewed = sqlx::query!(
            "update entries e set last_seen = greatest(e.last_seen, now()), updated_at = now()
            from import_listings l join import_sources s on s.id = l.source_id
            where l.entry_id = e.id and s.id = $1 and l.last_listed_at > s.last_ok_at - interval '1 hour'",
            source
        )
        .execute(&mut *tx)
        .await?;
        sqlx::query!(
            "update import_listings l set last_listed_at = now() from import_sources s
            where l.source_id = s.id and s.id = $1 and l.last_listed_at > s.last_ok_at - interval '1 hour'",
            source
        )
        .execute(&mut *tx)
        .await?;
        sqlx::query!("update import_sources set last_run_at = now(), last_ok_at = now() where id = $1", source)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        Ok(renewed.rows_affected())
    }

    /// Records how a run ended: its count and new `ETag`, or its error.
    pub async fn record_import(
        &self,
        source: &str,
        outcome: Result<(i32, Option<&str>), &str>,
    ) -> Result<(), sqlx::Error> {
        let (count, etag, error) = match outcome {
            Ok((count, etag)) => (Some(count), etag, None),
            Err(error) => (None, None, Some(error)),
        };
        sqlx::query!(
            "update import_sources set last_run_at = now(),
                last_ok_at = case when $4::text is null then now() else last_ok_at end,
                last_count = coalesce($2, last_count), etag = coalesce($3, etag), last_error = $4
            where id = $1",
            source,
            count,
            etag,
            error
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }
}
