use ostrakon_domain::StaffRole;
use ostrakon_domain::account::SessionScope;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::Store;

/// A live session and whose it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionAccount {
    pub session_id: Uuid,
    pub account_id: Uuid,
    pub email: String,
    pub second_factor: bool,
    pub role: Option<StaffRole>,
}

impl Store {
    pub async fn create_session(
        &self,
        account: Uuid,
        scope: SessionScope,
        secret_hash: &[u8],
    ) -> Result<Uuid, sqlx::Error> {
        sqlx::query_scalar!(
            "insert into sessions (account_id, scope, secret_hash) values ($1, $2, $3) returning id",
            account,
            scope as SessionScope,
            secret_hash
        )
        .fetch_one(&self.pool)
        .await
    }

    /// The session for a cookie's secret, if it is live: used within its scope's idle time and no
    /// older than its lifetime. Each use extends the idle time; the write happens at most once a minute.
    pub async fn session(
        &self,
        secret_hash: &[u8],
        scope: SessionScope,
    ) -> Result<Option<SessionAccount>, sqlx::Error> {
        let idle_since = OffsetDateTime::now_utc() - scope.idle();
        let born_since = OffsetDateTime::now_utc() - scope.lifetime();
        let found = sqlx::query!(
            r#"select s.id, s.account_id, a.email, s.second_factor_at is not null as "second_factor!",
                st.role as "role?: StaffRole", s.last_seen_at
            from sessions s join accounts a on a.id = s.account_id left join staff st on st.account_id = s.account_id
            where s.secret_hash = $1 and s.scope = $2 and s.last_seen_at > $3 and s.created_at > $4"#,
            secret_hash,
            scope as SessionScope,
            idle_since,
            born_since
        )
        .fetch_optional(&self.pool)
        .await?;
        let Some(row) = found else { return Ok(None) };
        if OffsetDateTime::now_utc() - row.last_seen_at > time::Duration::minutes(1) {
            sqlx::query!("update sessions set last_seen_at = now() where id = $1", row.id).execute(&self.pool).await?;
        }
        Ok(Some(SessionAccount {
            session_id: row.id,
            account_id: row.account_id,
            email: row.email,
            second_factor: row.second_factor,
            role: row.role,
        }))
    }

    pub async fn mark_second_factor(&self, session: Uuid) -> Result<(), sqlx::Error> {
        sqlx::query!("update sessions set second_factor_at = now() where id = $1", session).execute(&self.pool).await?;
        Ok(())
    }

    pub async fn end_session(&self, session: Uuid) -> Result<(), sqlx::Error> {
        sqlx::query!("delete from sessions where id = $1", session).execute(&self.pool).await?;
        Ok(())
    }
}
