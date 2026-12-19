//! Expiry and deadlines: unseen entries leave the feed, review copies never outlive 72 hours.

mod common;

use common::{domain, image, listed};
use ostrakon_domain::Status;
use ostrakon_store::Store;
use sqlx::PgPool;

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn unseen_entries_expire_by_kind(pool: PgPool) {
    let store = Store::from_pool(pool.clone());
    let old_domain = listed(&pool, &domain("old.xyz"), Status::Confirmed).await;
    let fresh = listed(&pool, &domain("fresh.xyz"), Status::Confirmed).await;
    let old_image = listed(&pool, &image("old.png", Some(1)), Status::Confirmed).await;
    for (id, days) in [(old_domain, 91), (fresh, 89), (old_image, 100)] {
        sqlx::query("update entries set first_seen = now() - make_interval(days => $2), last_seen = now() - make_interval(days => $2) where id = $1")
            .bind(id)
            .bind(days)
            .execute(&pool)
            .await
            .unwrap();
    }
    assert_eq!(store.expire_stale().await.unwrap(), 1, "domains after 90 days, images after 365");
    assert_eq!(store.entry(old_domain).await.unwrap().unwrap().status, Status::Expired);
    assert_eq!(store.entry(fresh).await.unwrap().unwrap().status, Status::Confirmed);
    assert_eq!(store.entry(old_image).await.unwrap().unwrap().status, Status::Confirmed);
    let removals: i64 =
        sqlx::query_scalar("select count(*) from changes where op = 'remove'").fetch_one(&pool).await.unwrap();
    assert_eq!(removals, 1);
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn copies_past_their_deadline_are_taken(pool: PgPool) {
    let store = Store::from_pool(pool.clone());
    let entry = listed(&pool, &image("x.png", Some(1)), Status::Candidate).await;
    sqlx::query("insert into evidence (entry_id, file_name, sealed_key, media_type, delete_after) values ($1, 'f1', '\\x00', 'image/jpeg', now() - interval '1 minute')")
        .bind(entry)
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(store.evidence_due_within(6).await.unwrap(), 1);
    assert_eq!(store.take_due_evidence().await.unwrap(), ["f1"]);
    assert!(store.take_due_evidence().await.unwrap().is_empty());
    assert!(store.evidence_files().await.unwrap().is_empty());
}
