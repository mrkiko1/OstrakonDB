//! Partner from Polar: the newest state wins, each delivery counts once, and the plan view agrees
//! with the domain crate on which statuses pay.

mod common;

use common::account;
use ostrakon_domain::{Plan, SubscriptionStatus};
use ostrakon_store::{Store, SubscriptionState};
use sqlx::PgPool;
use time::{Duration, OffsetDateTime};

fn state(account: uuid::Uuid, status: SubscriptionStatus, modified_at: OffsetDateTime) -> SubscriptionState {
    SubscriptionState {
        polar_id: "sub_1".into(),
        account,
        status,
        interval: Some(ostrakon_domain::Interval::Month),
        current_period_end: Some(modified_at + Duration::days(30)),
        cancel_at_period_end: false,
        modified_at,
    }
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn the_plan_view_agrees_with_the_domain_crate(pool: PgPool) {
    let store = Store::from_pool(pool.clone());
    let a = account(&pool, "a@example.com").await;
    let mut at = OffsetDateTime::now_utc();
    for &status in SubscriptionStatus::ALL {
        at += Duration::seconds(1);
        assert!(store.apply_subscription(&state(a, status, at)).await.unwrap());
        let want = if status.grants_partner() { Plan::Partner } else { Plan::Free };
        assert_eq!(store.plan_of(a).await.unwrap(), want, "{status}");
    }
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn an_older_delivery_never_overwrites_a_newer_one(pool: PgPool) {
    let store = Store::from_pool(pool.clone());
    let a = account(&pool, "a@example.com").await;
    let now = OffsetDateTime::now_utc();
    assert!(store.apply_subscription(&state(a, SubscriptionStatus::Active, now)).await.unwrap());
    assert!(
        !store.apply_subscription(&state(a, SubscriptionStatus::Incomplete, now - Duration::minutes(5))).await.unwrap()
    );
    assert_eq!(store.plan_of(a).await.unwrap(), Plan::Partner);
    assert!(store.apply_subscription(&state(a, SubscriptionStatus::Unpaid, now + Duration::minutes(5))).await.unwrap());
    assert_eq!(store.plan_of(a).await.unwrap(), Plan::Free, "cancelling lowers the limits");
    // a subscription for an account that no longer exists is dropped
    assert!(!store.apply_subscription(&state(uuid::Uuid::now_v7(), SubscriptionStatus::Active, now)).await.unwrap());
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn each_delivery_is_handled_once(pool: PgPool) {
    let store = Store::from_pool(pool.clone());
    assert!(store.first_delivery("msg_1").await.unwrap());
    assert!(!store.first_delivery("msg_1").await.unwrap());
    store.forget_delivery("msg_1").await.unwrap();
    assert!(store.first_delivery("msg_1").await.unwrap(), "a failed delivery is retried");
}
