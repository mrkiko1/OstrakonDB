use ostrakon_domain::Plan;
use uuid::Uuid;

use crate::Store;

impl Store {
    /// The account's plan, decided by the `account_plans` view alone.
    pub async fn plan_of(&self, account: Uuid) -> Result<Plan, sqlx::Error> {
        let plan =
            sqlx::query_scalar!(r#"select plan as "plan!: Plan" from account_plans where account_id = $1"#, account)
                .fetch_optional(&self.pool)
                .await?;
        Ok(plan.unwrap_or(Plan::Free))
    }

    /// Gives an account Partner by hand, or takes the grant away.
    pub async fn set_partner_grant(
        &self,
        account: Uuid,
        granted: bool,
        by: Uuid,
        reason: &str,
    ) -> Result<(), sqlx::Error> {
        let mut tx = self.pool.begin().await?;
        if granted {
            sqlx::query!(
                "insert into partner_grants (account_id, granted_by, reason) values ($1, $2, $3)
                on conflict (account_id) do update set granted_by = excluded.granted_by, reason = excluded.reason",
                account,
                by,
                reason
            )
            .execute(&mut *tx)
            .await?;
        } else {
            sqlx::query!("delete from partner_grants where account_id = $1", account).execute(&mut *tx).await?;
        }
        let action = if granted { "account.partner_grant" } else { "account.partner_revoke" };
        let target = account.to_string();
        crate::audit::append(&mut tx, Some(by), action, Some(&target), serde_json::json!({ "reason": reason })).await?;
        tx.commit().await
    }
}
