//! The append-only audit log. Lines are written in the same transaction as the action they record.

use serde_json::Value;
use sqlx::PgConnection;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::Store;

/// Most lines one page of the log returns.
pub const AUDIT_PAGE: i64 = 100;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuditLine {
    pub id: i64,
    pub at: OffsetDateTime,
    pub actor: Option<String>,
    pub action: String,
    pub target: Option<String>,
    pub detail: Value,
}

pub(crate) async fn append(
    conn: &mut PgConnection,
    actor: Option<Uuid>,
    action: &str,
    target: Option<&str>,
    detail: Value,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "insert into audit_log (actor_id, action, target, detail) values ($1, $2, $3, $4)",
        actor,
        action,
        target,
        detail
    )
    .execute(conn)
    .await?;
    Ok(())
}

impl Store {
    /// Records an action that has no other write of its own, such as viewing an image.
    pub async fn audit(
        &self,
        actor: Option<Uuid>,
        action: &str,
        target: Option<&str>,
        detail: Value,
    ) -> Result<(), sqlx::Error> {
        let mut conn = self.pool.acquire().await?;
        append(&mut conn, actor, action, target, detail).await
    }

    /// The newest lines older than `before`, newest first.
    pub async fn audit_page(&self, before: Option<i64>) -> Result<Vec<AuditLine>, sqlx::Error> {
        sqlx::query_as!(
            AuditLine,
            r#"select l.id, l.at, a.email as "actor?", l.action, l.target, l.detail
            from audit_log l left join accounts a on a.id = l.actor_id
            where l.id < coalesce($1, 9223372036854775807)
            order by l.id desc limit $2"#,
            before,
            AUDIT_PAGE
        )
        .fetch_all(&self.pool)
        .await
    }
}
