//! Polar subscriptions. Every delivery carries the subscription's whole state, so storing the newest
//! state is enough: order and repeats do not matter.

use ostrakon_domain::{Interval, SubscriptionStatus};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::Store;

/// A subscription's state as Polar last reported it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubscriptionState {
    pub polar_id: String,
    pub account: Uuid,
    pub status: SubscriptionStatus,
    pub interval: Option<Interval>,
    pub current_period_end: Option<OffsetDateTime>,
    pub cancel_at_period_end: bool,
    pub modified_at: OffsetDateTime,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Subscription {
    pub status: SubscriptionStatus,
    pub interval: Option<Interval>,
    pub current_period_end: Option<OffsetDateTime>,
    pub cancel_at_period_end: bool,
}

impl Store {
    /// Whether this delivery was already handled.
    pub async fn delivered(&self, webhook_id: &str) -> Result<bool, sqlx::Error> {
        sqlx::query_scalar!(r#"select exists (select 1 from webhook_events where id = $1) as "seen!""#, webhook_id)
            .fetch_one(&self.pool)
            .await
    }

    /// Notes a delivery once it is handled. Until then a retry is handled again, which is harmless:
    /// a state is stored only when it is no older than the one there.
    pub async fn mark_delivered(&self, webhook_id: &str) -> Result<(), sqlx::Error> {
        sqlx::query!("insert into webhook_events (id) values ($1) on conflict do nothing", webhook_id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    /// Stores a subscription's state unless a newer one is already stored. False when it was older
    /// or its account no longer exists.
    pub async fn apply_subscription(&self, s: &SubscriptionState) -> Result<bool, sqlx::Error> {
        let done = sqlx::query!(
            "insert into subscriptions (polar_id, account_id, status, interval, current_period_end, cancel_at_period_end,
                polar_modified_at)
            select $1, $2, $3, $4, $5, $6, $7 where exists (select 1 from accounts where id = $2)
            on conflict (polar_id) do update set status = excluded.status, interval = excluded.interval,
                current_period_end = excluded.current_period_end, cancel_at_period_end = excluded.cancel_at_period_end,
                polar_modified_at = excluded.polar_modified_at, updated_at = now()
            where subscriptions.polar_modified_at <= excluded.polar_modified_at",
            s.polar_id,
            s.account,
            s.status as SubscriptionStatus,
            s.interval as Option<Interval>,
            s.current_period_end,
            s.cancel_at_period_end,
            s.modified_at
        )
        .execute(&self.pool)
        .await?;
        Ok(done.rows_affected() == 1)
    }

    /// The account's most recently changed subscription.
    pub async fn subscription_of(&self, account: Uuid) -> Result<Option<Subscription>, sqlx::Error> {
        sqlx::query_as!(
            Subscription,
            r#"select status as "status: SubscriptionStatus", interval as "interval: Interval", current_period_end,
                cancel_at_period_end
            from subscriptions where account_id = $1 order by polar_modified_at desc limit 1"#,
            account
        )
        .fetch_optional(&self.pool)
        .await
    }

    pub async fn prune_deliveries(&self) -> Result<u64, sqlx::Error> {
        let done = sqlx::query!("delete from webhook_events where received_at < now() - interval '30 days'")
            .execute(&self.pool)
            .await?;
        Ok(done.rows_affected())
    }
}
