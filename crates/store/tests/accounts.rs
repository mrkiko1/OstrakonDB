//! Accounts: one account can never reach another's keys; sessions, links and codes work once and
//! expire; usage adds up; the plan follows grants.

mod common;

use common::account;
use ostrakon_domain::account::{EmailPurpose, SessionScope};
use ostrakon_domain::{Email, Plan};
use ostrakon_store::{DeleteError, KeyError, Store, UsageRow};
use sqlx::PgPool;

fn hash(n: u8) -> [u8; 32] {
    [n; 32]
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn keys_belong_to_one_account(pool: PgPool) {
    let store = Store::from_pool(pool.clone());
    let (alice, mallory) = (account(&pool, "alice@example.com").await, account(&pool, "mallory@example.com").await);
    let key = store.create_key(alice, "bot", &hash(1), "abcd").await.unwrap();
    assert!(!store.revoke_key(mallory, key).await.unwrap(), "another account cannot revoke it");
    assert!(store.keys(mallory).await.unwrap().is_empty(), "nor see it");
    assert_eq!(store.authenticate_key(&hash(1)).await.unwrap().map(|k| k.account_id), Some(alice));
    assert!(store.revoke_key(alice, key).await.unwrap());
    assert_eq!(store.authenticate_key(&hash(1)).await.unwrap(), None, "a revoked key stops at once");
    assert!(!store.revoke_key(alice, key).await.unwrap());
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn keys_need_a_confirmed_address_and_stop_at_twenty(pool: PgPool) {
    let store = Store::from_pool(pool.clone());
    let new = store.create_account(&Email::parse("new@example.com").unwrap(), "x").await.unwrap().unwrap();
    assert!(matches!(store.create_key(new, "bot", &hash(1), "abcd").await, Err(KeyError::Unconfirmed)));
    store.confirm_email(new).await.unwrap();
    // twenty at once still stop at twenty: the account row is locked while counting
    let tasks: Vec<_> = (0..25u8)
        .map(|i| {
            let store = store.clone();
            tokio::spawn(async move { store.create_key(new, "bot", &hash(i + 10), "abcd").await.is_ok() })
        })
        .collect();
    let mut made = 0;
    for t in tasks {
        made += usize::from(t.await.unwrap());
    }
    assert_eq!(made, 20);
    assert_eq!(store.keys(new).await.unwrap().len(), 20);
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn an_address_has_one_account(pool: PgPool) {
    let store = Store::from_pool(pool.clone());
    let email = Email::parse("Same@Example.com").unwrap();
    assert!(store.create_account(&email, "x").await.unwrap().is_some());
    assert!(store.create_account(&Email::parse("same@example.com").unwrap(), "y").await.unwrap().is_none());
    assert!(store.email_known(&email).await.unwrap());
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn sessions_keep_to_their_scope_and_idle_out(pool: PgPool) {
    let store = Store::from_pool(pool.clone());
    let a = account(&pool, "a@example.com").await;
    let id = store.create_session(a, SessionScope::Site, &hash(1)).await.unwrap();
    assert!(store.session(&hash(1), SessionScope::Site).await.unwrap().is_some());
    assert!(
        store.session(&hash(1), SessionScope::Staff).await.unwrap().is_none(),
        "a site cookie never opens the console"
    );
    sqlx::query("update sessions set last_seen_at = now() - interval '31 days'").execute(&pool).await.unwrap();
    assert!(store.session(&hash(1), SessionScope::Site).await.unwrap().is_none());
    store.end_session(id).await.unwrap();

    let keep = store.create_session(a, SessionScope::Site, &hash(2)).await.unwrap();
    store.create_session(a, SessionScope::Site, &hash(3)).await.unwrap();
    store.set_password(a, "new", Some(keep)).await.unwrap();
    assert!(store.session(&hash(2), SessionScope::Site).await.unwrap().is_some());
    assert!(store.session(&hash(3), SessionScope::Site).await.unwrap().is_none(), "a new password ends the others");
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn mailed_links_work_once_for_their_purpose(pool: PgPool) {
    let store = Store::from_pool(pool.clone());
    let a = account(&pool, "a@example.com").await;
    store.create_email_token(a, EmailPurpose::Reset, &hash(1)).await.unwrap();
    assert_eq!(store.consume_email_token(&hash(1), EmailPurpose::Confirm).await.unwrap(), None);
    assert_eq!(store.consume_email_token(&hash(1), EmailPurpose::Reset).await.unwrap(), Some(a));
    assert_eq!(store.consume_email_token(&hash(1), EmailPurpose::Reset).await.unwrap(), None);
    store.create_email_token(a, EmailPurpose::Reset, &hash(2)).await.unwrap();
    store.create_email_token(a, EmailPurpose::Reset, &hash(3)).await.unwrap();
    assert_eq!(
        store.consume_email_token(&hash(2), EmailPurpose::Reset).await.unwrap(),
        None,
        "a newer link replaces it"
    );
    sqlx::query("update email_tokens set expires_at = now() - interval '1 second'").execute(&pool).await.unwrap();
    assert_eq!(store.consume_email_token(&hash(3), EmailPurpose::Reset).await.unwrap(), None);
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn each_code_works_once(pool: PgPool) {
    let store = Store::from_pool(pool.clone());
    let a = account(&pool, "a@example.com").await;
    assert!(store.put_totp_secret(a, b"sealed").await.unwrap());
    assert!(store.accept_totp_step(a, 100).await.unwrap());
    assert!(!store.accept_totp_step(a, 100).await.unwrap(), "replayed");
    assert!(!store.accept_totp_step(a, 99).await.unwrap(), "older");
    assert!(!store.put_totp_secret(a, b"other").await.unwrap(), "a confirmed secret is never replaced");
    assert_eq!(store.totp_secret(a).await.unwrap(), Some((b"sealed".to_vec(), true)));
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn usage_adds_up_by_day_and_month(pool: PgPool) {
    let store = Store::from_pool(pool.clone());
    let a = account(&pool, "a@example.com").await;
    let today = time::OffsetDateTime::now_utc().date();
    let old = today - time::Duration::days(40);
    let rows = [
        UsageRow { account: a, day: today, lookups: 5 },
        UsageRow { account: a, day: today, lookups: 7 },
        UsageRow { account: a, day: old, lookups: 100 },
    ];
    store.add_usage(&rows).await.unwrap();
    store.add_usage(&rows[..1]).await.unwrap();
    assert_eq!(store.month_usage(a).await.unwrap(), 17);
    let daily = store.daily_usage(a).await.unwrap();
    assert_eq!((daily.len(), daily.last().copied()), (30, Some(17)));
    // a deleted account's counts are dropped, not an error
    store.add_usage(&[UsageRow { account: uuid::Uuid::now_v7(), day: today, lookups: 1 }]).await.unwrap();
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn grants_raise_the_plan_and_subscriptions_block_deletion(pool: PgPool) {
    let store = Store::from_pool(pool.clone());
    let (a, admin) = (account(&pool, "a@example.com").await, account(&pool, "admin@example.com").await);
    assert_eq!(store.plan_of(a).await.unwrap(), Plan::Free);
    store.set_partner_grant(a, true, admin, "early supporter").await.unwrap();
    assert_eq!(store.plan_of(a).await.unwrap(), Plan::Partner);
    store.set_partner_grant(a, false, admin, "ended").await.unwrap();
    assert_eq!(store.plan_of(a).await.unwrap(), Plan::Free);

    sqlx::query("insert into subscriptions (polar_id, account_id, status, polar_modified_at) values ('sub_1', $1, 'active', now())")
        .bind(a)
        .execute(&pool)
        .await
        .unwrap();
    assert!(matches!(store.delete_account(a).await, Err(DeleteError::Subscribed)));
    sqlx::query("update subscriptions set status = 'canceled'").execute(&pool).await.unwrap();
    store.delete_account(a).await.unwrap();
    assert!(store.account(a).await.unwrap().is_none());
}
