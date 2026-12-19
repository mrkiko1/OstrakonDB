use ostrakon_domain::{Email, StaffRole};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::Store;
use crate::audit::append;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    pub id: Uuid,
    pub email: String,
    pub email_confirmed_at: Option<OffsetDateTime>,
    pub discord_id: Option<i64>,
    pub created_at: OffsetDateTime,
    pub password_changed_at: OffsetDateTime,
}

/// What a sign in checks the password against.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Credentials {
    pub id: Uuid,
    pub password_hash: String,
}

#[derive(Debug, thiserror::Error)]
pub enum DeleteError {
    #[error("Cancel Partner in the billing portal first, so you are not charged for an account that is gone.")]
    Subscribed,
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

impl Store {
    /// Creates an account. `None` when the address already has one.
    pub async fn create_account(&self, email: &Email, password_hash: &str) -> Result<Option<Uuid>, sqlx::Error> {
        sqlx::query_scalar!(
            "insert into accounts (email, password_hash) values ($1, $2) on conflict (email) do nothing returning id",
            email.as_str(),
            password_hash
        )
        .fetch_optional(&self.pool)
        .await
    }

    pub async fn email_known(&self, email: &Email) -> Result<bool, sqlx::Error> {
        sqlx::query_scalar!(r#"select exists (select 1 from accounts where email = $1) as "known!""#, email.as_str())
            .fetch_one(&self.pool)
            .await
    }

    pub async fn credentials(&self, email: &Email) -> Result<Option<Credentials>, sqlx::Error> {
        sqlx::query_as!(Credentials, "select id, password_hash from accounts where email = $1", email.as_str())
            .fetch_optional(&self.pool)
            .await
    }

    pub async fn password_hash(&self, account: Uuid) -> Result<Option<String>, sqlx::Error> {
        sqlx::query_scalar!("select password_hash from accounts where id = $1", account)
            .fetch_optional(&self.pool)
            .await
    }

    pub async fn account(&self, account: Uuid) -> Result<Option<Account>, sqlx::Error> {
        sqlx::query_as!(
            Account,
            "select id, email, email_confirmed_at, discord_id, created_at, password_changed_at from accounts where id = $1",
            account
        )
        .fetch_optional(&self.pool)
        .await
    }

    /// Sets a new password and ends every session but `keep`.
    pub async fn set_password(&self, account: Uuid, hash: &str, keep: Option<Uuid>) -> Result<(), sqlx::Error> {
        let mut tx = self.pool.begin().await?;
        sqlx::query!(
            "update accounts set password_hash = $2, password_changed_at = now() where id = $1",
            account,
            hash
        )
        .execute(&mut *tx)
        .await?;
        sqlx::query!("delete from sessions where account_id = $1 and id is distinct from $2", account, keep)
            .execute(&mut *tx)
            .await?;
        // a reset link mailed before the change must not undo it
        sqlx::query!("delete from email_tokens where account_id = $1 and purpose = 'reset'", account)
            .execute(&mut *tx)
            .await?;
        tx.commit().await
    }

    pub async fn confirm_email(&self, account: Uuid) -> Result<(), sqlx::Error> {
        sqlx::query!(
            "update accounts set email_confirmed_at = coalesce(email_confirmed_at, now()) where id = $1",
            account
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    /// Deletes the account with its keys and sessions. Refused while a subscription is paying.
    pub async fn delete_account(&self, account: Uuid) -> Result<(), DeleteError> {
        let mut tx = self.pool.begin().await?;
        let paying = sqlx::query_scalar!(
            r#"select exists (select 1 from subscriptions where account_id = $1
                and status in ('active', 'trialing', 'past_due') and not cancel_at_period_end) as "paying!""#,
            account
        )
        .fetch_one(&mut *tx)
        .await?;
        if paying {
            return Err(DeleteError::Subscribed);
        }
        sqlx::query!("delete from accounts where id = $1", account).execute(&mut *tx).await?;
        tx.commit().await?;
        Ok(())
    }

    /// Links a Discord account. False when another account already linked it.
    pub async fn link_discord(&self, account: Uuid, discord_id: i64) -> Result<bool, sqlx::Error> {
        let linked = sqlx::query!(
            "update accounts set discord_id = $2, discord_linked_at = now()
            where id = $1 and not exists (select 1 from accounts where discord_id = $2 and id <> $1)",
            account,
            discord_id
        )
        .execute(&self.pool)
        .await?;
        Ok(linked.rows_affected() == 1)
    }

    pub async fn unlink_discord(&self, account: Uuid) -> Result<(), sqlx::Error> {
        sqlx::query!("update accounts set discord_id = null, discord_linked_at = null where id = $1", account)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn staff_role(&self, account: Uuid) -> Result<Option<StaffRole>, sqlx::Error> {
        sqlx::query_scalar!(r#"select role as "role: StaffRole" from staff where account_id = $1"#, account)
            .fetch_optional(&self.pool)
            .await
    }

    /// Makes an account staff, or changes its role. False when no account has that address.
    pub async fn set_staff(&self, email: &Email, role: StaffRole, by: Option<Uuid>) -> Result<bool, sqlx::Error> {
        let mut tx = self.pool.begin().await?;
        let done = sqlx::query!(
            "insert into staff (account_id, role, added_by) select id, $2, $3 from accounts where email = $1
            on conflict (account_id) do update set role = excluded.role",
            email.as_str(),
            role as StaffRole,
            by
        )
        .execute(&mut *tx)
        .await?;
        if done.rows_affected() != 1 {
            return Ok(false);
        }
        append(&mut tx, by, "staff.add", Some(email.as_str()), serde_json::json!({ "role": role })).await?;
        tx.commit().await?;
        Ok(true)
    }
}
