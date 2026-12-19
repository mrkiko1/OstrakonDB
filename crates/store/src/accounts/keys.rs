use ostrakon_domain::Plan;
use ostrakon_domain::account::MAX_KEYS;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::Store;

/// A live key as the dashboard lists it. The secret itself is never stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyRow {
    pub id: Uuid,
    pub name: String,
    pub hint: String,
    pub created_at: OffsetDateTime,
    pub last_used_at: Option<OffsetDateTime>,
    pub can_submit: bool,
}

/// Who a request's key belongs to and what it may do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyAuth {
    pub key_id: Uuid,
    pub account_id: Uuid,
    pub can_submit: bool,
    pub plan: Plan,
}

/// A key as staff see it on the submitters page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Submitter {
    pub key_id: Uuid,
    pub name: String,
    pub email: String,
    pub can_submit: bool,
    pub submissions: i64,
    pub created_at: OffsetDateTime,
}

#[derive(Debug, thiserror::Error)]
pub enum KeyError {
    #[error("Confirm your email address first. We sent you a link when you signed up.")]
    Unconfirmed,
    #[error("An account can hold up to 20 keys. Revoke one you no longer use.")]
    TooMany,
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

impl Store {
    /// Creates a key for a confirmed account below the key limit. The account row is locked first and
    /// the keys counted in a second statement, whose fresh snapshot sees every key made by a request
    /// that held the lock before: counting in the locking statement would read a stale snapshot.
    pub async fn create_key(
        &self,
        account: Uuid,
        name: &str,
        secret_hash: &[u8],
        hint: &str,
    ) -> Result<Uuid, KeyError> {
        let mut tx = self.pool.begin().await?;
        sqlx::query!("select id from accounts where id = $1 for update", account).fetch_one(&mut *tx).await?;
        let row = sqlx::query!(
            r#"select email_confirmed_at is not null as "confirmed!",
                (select count(*) from api_keys where account_id = $1 and revoked_at is null) as "keys!"
            from accounts where id = $1"#,
            account
        )
        .fetch_one(&mut *tx)
        .await?;
        if !row.confirmed {
            return Err(KeyError::Unconfirmed);
        }
        if row.keys >= MAX_KEYS {
            return Err(KeyError::TooMany);
        }
        let id = sqlx::query_scalar!(
            "insert into api_keys (account_id, name, secret_hash, hint) values ($1, $2, $3, $4) returning id",
            account,
            name,
            secret_hash,
            hint
        )
        .fetch_one(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(id)
    }

    pub async fn keys(&self, account: Uuid) -> Result<Vec<KeyRow>, sqlx::Error> {
        sqlx::query_as!(
            KeyRow,
            r#"select id, name, hint, created_at, last_used_at, submit_approved_at is not null as "can_submit!"
            from api_keys where account_id = $1 and revoked_at is null order by created_at"#,
            account
        )
        .fetch_all(&self.pool)
        .await
    }

    /// Revokes one of the account's own keys. False when it has no such live key.
    pub async fn revoke_key(&self, account: Uuid, key: Uuid) -> Result<bool, sqlx::Error> {
        let done = sqlx::query!(
            "update api_keys set revoked_at = now() where id = $1 and account_id = $2 and revoked_at is null",
            key,
            account
        )
        .execute(&self.pool)
        .await?;
        Ok(done.rows_affected() == 1)
    }

    /// The live key with this secret, its account's plan and whether it may submit.
    pub async fn authenticate_key(&self, secret_hash: &[u8]) -> Result<Option<KeyAuth>, sqlx::Error> {
        sqlx::query_as!(
            KeyAuth,
            r#"select k.id as key_id, k.account_id, k.submit_approved_at is not null as "can_submit!",
                p.plan as "plan!: Plan"
            from api_keys k join account_plans p on p.account_id = k.account_id
            where k.secret_hash = $1 and k.revoked_at is null"#,
            secret_hash
        )
        .fetch_optional(&self.pool)
        .await
    }

    /// Notes that a key was used, at most once a minute.
    pub async fn touch_key(&self, key: Uuid) -> Result<(), sqlx::Error> {
        sqlx::query!(
            "update api_keys set last_used_at = now()
            where id = $1 and (last_used_at is null or last_used_at < now() - interval '1 minute')",
            key
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    /// Live keys, approved submitters first, then the newest.
    pub async fn submitters(&self) -> Result<Vec<Submitter>, sqlx::Error> {
        sqlx::query_as!(
            Submitter,
            r#"select k.id as key_id, k.name, a.email, k.submit_approved_at is not null as "can_submit!",
                (select count(*) from submissions s where s.api_key_id = k.id) as "submissions!", k.created_at
            from api_keys k join accounts a on a.id = k.account_id
            where k.revoked_at is null
            order by k.submit_approved_at is null, k.created_at desc limit 200"#
        )
        .fetch_all(&self.pool)
        .await
    }

    /// Lets a key submit, or stops it. False when there is no such live key.
    pub async fn set_submit_approval(&self, key: Uuid, approved: bool, by: Uuid) -> Result<bool, sqlx::Error> {
        let mut tx = self.pool.begin().await?;
        let done = sqlx::query!(
            "update api_keys set
                submit_approved_at = case when $2 then coalesce(submit_approved_at, now()) end,
                submit_approved_by = case when $2 then $3::uuid end
            where id = $1 and revoked_at is null",
            key,
            approved,
            by
        )
        .execute(&mut *tx)
        .await?;
        if done.rows_affected() != 1 {
            return Ok(false);
        }
        let action = if approved { "key.approve" } else { "key.unapprove" };
        crate::audit::append(&mut tx, Some(by), action, Some(&key.to_string()), serde_json::json!({})).await?;
        tx.commit().await?;
        Ok(true)
    }
}

/// A submission one of the account's keys sent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountSubmission {
    pub kind: ostrakon_domain::EntryKind,
    pub value: Option<String>,
    pub status: ostrakon_domain::Status,
    pub created_at: OffsetDateTime,
}

impl Store {
    /// The newest 50 submissions from the account's keys, revoked keys included.
    pub async fn account_submissions(&self, account: Uuid) -> Result<Vec<AccountSubmission>, sqlx::Error> {
        sqlx::query_as!(
            AccountSubmission,
            r#"select e.kind as "kind: ostrakon_domain::EntryKind", e.value, e.status as "status: ostrakon_domain::Status",
                s.created_at
            from submissions s join api_keys k on k.id = s.api_key_id join entries e on e.id = s.entry_id
            where k.account_id = $1 order by s.created_at desc limit 50"#,
            account
        )
        .fetch_all(&self.pool)
        .await
    }
}
