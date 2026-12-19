use uuid::Uuid;

use crate::Store;

impl Store {
    /// The sealed TOTP secret and whether it was confirmed with a first code.
    pub async fn totp_secret(&self, account: Uuid) -> Result<Option<(Vec<u8>, bool)>, sqlx::Error> {
        let row = sqlx::query!(
            r#"select sealed_secret, confirmed_at is not null as "confirmed!" from totp_secrets where account_id = $1"#,
            account
        )
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.map(|r| (r.sealed_secret, r.confirmed)))
    }

    /// Stores a new secret while none is confirmed. False once one is confirmed: it is never replaced
    /// from the console, only by an admin removing it.
    pub async fn put_totp_secret(&self, account: Uuid, sealed: &[u8]) -> Result<bool, sqlx::Error> {
        let put = sqlx::query!(
            "insert into totp_secrets (account_id, sealed_secret) values ($1, $2)
            on conflict (account_id) do update set sealed_secret = excluded.sealed_secret, last_step = 0
            where totp_secrets.confirmed_at is null",
            account,
            sealed
        )
        .execute(&self.pool)
        .await?;
        Ok(put.rows_affected() == 1)
    }

    /// Accepts a code's time step once, and confirms the secret on its first use. False when this or
    /// a later step was already used.
    pub async fn accept_totp_step(&self, account: Uuid, step: i64) -> Result<bool, sqlx::Error> {
        let used = sqlx::query!(
            "update totp_secrets set last_step = $2, confirmed_at = coalesce(confirmed_at, now())
            where account_id = $1 and last_step < $2",
            account,
            step
        )
        .execute(&self.pool)
        .await?;
        Ok(used.rows_affected() == 1)
    }

    /// Removes an account's authenticator, so its next sign in sets up a new one, and ends its staff
    /// sessions. False when no account has that address.
    pub async fn reset_totp(&self, email: &ostrakon_domain::Email) -> Result<bool, sqlx::Error> {
        let mut tx = self.pool.begin().await?;
        let Some(account) = sqlx::query_scalar!("select id from accounts where email = $1", email.as_str())
            .fetch_optional(&mut *tx)
            .await?
        else {
            return Ok(false);
        };
        sqlx::query!("delete from totp_secrets where account_id = $1", account).execute(&mut *tx).await?;
        sqlx::query!("delete from sessions where account_id = $1 and scope = 'staff'", account)
            .execute(&mut *tx)
            .await?;
        crate::audit::append(&mut tx, None, "staff.totp_reset", Some(&account.to_string()), serde_json::json!({}))
            .await?;
        tx.commit().await?;
        Ok(true)
    }
}
