//! The schema enforces what must never happen, whatever code writes to it.

mod common;

use common::{domain, image};
use ostrakon_domain::account::{EmailPurpose, SessionScope};
use ostrakon_domain::{
    ActorKind, AppealProof, AppealStatus, Category, ChangeOp, EntryKind, ImportFilter, Interval, Plan, StaffRole,
    Status, SubscriptionStatus, Verdict,
};
use ostrakon_store::{MIGRATOR, Store};
use sqlx::{AssertSqlSafe, PgPool};

async fn refused(pool: &PgPool, sql: &str) -> String {
    // every statement here is fixed test text, never input
    match sqlx::query(AssertSqlSafe(sql.to_owned())).execute(pool).await {
        Ok(_) => panic!("accepted: {sql}"),
        Err(e) => e.to_string(),
    }
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn enum_labels_match_the_domain_crate(pool: PgPool) {
    async fn labels(pool: &PgPool, pg_type: &str) -> Vec<String> {
        // pg_type is one of our own constants, never input
        let sql = format!("select enum_range(null::{pg_type})::text[]");
        sqlx::query_scalar(AssertSqlSafe(sql)).fetch_one(pool).await.unwrap()
    }
    macro_rules! check {
        ($($t:ty),+) => {$(
            let ours: Vec<&str> = <$t>::ALL.iter().map(|v| v.label()).collect();
            assert_eq!(labels(&pool, <$t>::PG_TYPE).await, ours, "{}", <$t>::PG_TYPE);
        )+};
    }
    check!(Category, EntryKind, Status, ActorKind, Verdict, StaffRole, ChangeOp);
    check!(Plan, AppealStatus, AppealProof, SessionScope, EmailPurpose, SubscriptionStatus, Interval, ImportFilter);
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn images_take_every_category_but_adult_bait(pool: PgPool) {
    let store = Store::from_pool(pool.clone());
    for (i, &category) in Category::ALL.iter().enumerate() {
        let added = store.insert_candidate(&image(&format!("{i}.png"), Some(1)), category).await;
        assert_eq!(added.is_ok(), category.takes_images(), "{category}");
        store.insert_candidate(&domain(&format!("c{i}.com")), category).await.unwrap();
    }
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn entry_rows_have_one_shape_per_kind(pool: PgPool) {
    let hash = "'\\x0000000000000000000000000000000000000000000000000000000000000000'";
    for sql in [
        format!("insert into entries (kind, value, sha256, category) values ('domain', 'a.com', {hash}, 'spam')"),
        "insert into entries (kind, value, dhash, category) values ('url', 'a.com/', 1, 'spam')".into(),
        "insert into entries (kind, category) values ('domain', 'spam')".into(),
        "insert into entries (kind, value, sha256, category) values ('image', 'x', null, 'spam')".into(),
        "insert into entries (kind, sha256, category) values ('image', '\\x00', 'spam')".into(),
        "insert into entries (kind, value, category, first_seen, last_seen) values ('domain', 'a.com', 'spam', now(), now() - interval '1 day')".into(),
    ] {
        refused(&pool, &sql).await;
    }
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn accounts_keep_one_lowercase_email_and_whole_discord_links(pool: PgPool) {
    let insert = "insert into accounts (email, password_hash) values ('alex@example.com', 'x')";
    sqlx::query(insert).execute(&pool).await.unwrap();
    assert!(refused(&pool, insert).await.contains("accounts_email"));
    refused(&pool, "insert into accounts (email, password_hash) values ('Alex@example.org', 'x')").await;
    refused(&pool, "update accounts set discord_id = 80351110224678912").await;
    refused(&pool, "update accounts set discord_id = -1, discord_linked_at = now()").await;
    sqlx::query("update accounts set discord_id = 80351110224678912, discord_linked_at = now()")
        .execute(&pool)
        .await
        .unwrap();
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn the_audit_log_is_append_only(pool: PgPool) {
    sqlx::query("insert into audit_log (action, target) values ('entry.confirm', 'x')").execute(&pool).await.unwrap();
    for sql in ["update audit_log set target = 'y'", "delete from audit_log", "truncate audit_log"] {
        assert!(refused(&pool, sql).await.contains("append only"), "{sql}");
    }
    refused(&pool, "insert into audit_log (action) values ('Entry Confirm')").await;
    let rows: i64 = sqlx::query_scalar("select count(*) from audit_log").fetch_one(&pool).await.unwrap();
    assert_eq!(rows, 1);
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn feed_numbers_are_unique_and_only_on_published_changes(pool: PgPool) {
    let id = Store::from_pool(pool.clone()).insert_candidate(&domain("a.com"), Category::Spam).await.unwrap().id;
    let add = format!("insert into changes (entry_id, op) values ('{id}', 'upsert')");
    for _ in 0..2 {
        sqlx::query(AssertSqlSafe(add.clone())).execute(&pool).await.unwrap();
    }
    refused(&pool, "update changes set seq = 1").await;
    refused(&pool, "update changes set seq = id, published_at = now()").await;
    sqlx::query("update changes set seq = id, published_at = now(), line = '{}'").execute(&pool).await.unwrap();
    refused(&pool, "update changes set seq = 7").await;
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn migrating_again_changes_nothing(pool: PgPool) {
    MIGRATOR.run(&pool).await.unwrap();
    Store::from_pool(pool).migrate().await.unwrap();
}
