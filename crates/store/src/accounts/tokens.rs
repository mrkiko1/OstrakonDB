use ostrakon_domain::account::EmailPurpose;
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

use crate::Store;

/// How long a Discord link may take from leaving the site to coming back.
const OAUTH_STATE: Duration = Duration::minutes(10);

impl Store {
    /// Stores a mailed link's secret, replacing any earlier link for the same purpose.
    pub async fn create_email_token(
        &self,
        account: Uuid,
        purpose: EmailPurpose,
        secret_hash: &[u8],
    ) -> Result<(), sqlx::Error> {
        let mut tx = self.pool.begin().await?;
        sqlx::query!(
            "delete from email_tokens where account_id = $1 and purpose = $2",
            account,
            purpose as EmailPurpose
        )
        .execute(&mut *tx)
        .await?;
        sqlx::query!(
            "insert into email_tokens (secret_hash, account_id, purpose, expires_at) values ($1, $2, $3, $4)",
            secret_hash,
            account,
            purpose as EmailPurpose,
            OffsetDateTime::now_utc() + purpose.lifetime()
        )
        .execute(&mut *tx)
        .await?;
        tx.commit().await
    }

    /// Uses up a mailed link and returns its account. A link works once, before it expires.
    pub async fn consume_email_token(
        &self,
        secret_hash: &[u8],
        purpose: EmailPurpose,
    ) -> Result<Option<Uuid>, sqlx::Error> {
        sqlx::query_scalar!(
            "delete from email_tokens where secret_hash = $1 and purpose = $2 and expires_at > now() returning account_id",
            secret_hash,
            purpose as EmailPurpose
        )
        .fetch_optional(&self.pool)
        .await
    }

    pub async fn create_oauth_state(&self, account: Uuid, secret_hash: &[u8]) -> Result<(), sqlx::Error> {
        sqlx::query!(
            "insert into oauth_states (secret_hash, account_id, expires_at) values ($1, $2, $3)",
            secret_hash,
            account,
            OffsetDateTime::now_utc() + OAUTH_STATE
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    /// Uses up a Discord link's state. It must come back to the account that started it.
    pub async fn consume_oauth_state(&self, secret_hash: &[u8], account: Uuid) -> Result<bool, sqlx::Error> {
        let used = sqlx::query!(
            "delete from oauth_states where secret_hash = $1 and account_id = $2 and expires_at > now()",
            secret_hash,
            account
        )
        .execute(&self.pool)
        .await?;
        Ok(used.rows_affected() == 1)
    }
}
