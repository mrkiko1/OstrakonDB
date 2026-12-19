//! One test for each way the store could once be led astray.

mod common;

use common::{account, domain, image, listed, url};
use ostrakon_domain::{ActorKind, Category, Status};
use ostrakon_store::{AppealError, Decision, NewAppeal, ReviewError, Source, Store, Submission};
use sqlx::PgPool;
use uuid::Uuid;

async fn send(store: &Store, pool: &PgPool, subject: &ostrakon_domain::Subject) -> Uuid {
    let owner = sqlx::query_scalar::<_, Uuid>("select id from accounts limit 1").fetch_one(pool).await.unwrap();
    let key = common::key(pool, owner, true).await;
    let submission = Submission { subject, category: Category::Crypto, source: Source::Key(key), evidence: None };
    store.submit(submission).await.unwrap().entry_id
}

async fn confirm(store: &Store, entry: Uuid, by: Uuid) -> Result<Option<Status>, ReviewError> {
    assert!(store.claim(entry, by).await.unwrap());
    store.decide(entry, by, ActorKind::Human, Decision::Confirm(Category::Crypto)).await.map(|d| d.status)
}

async fn value(pool: &PgPool, entry: Uuid) -> String {
    sqlx::query_scalar("select value from entries where id = $1").bind(entry).fetch_one(pool).await.unwrap()
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn approvals_from_before_a_revocation_do_not_count(pool: PgPool) {
    let store = Store::from_pool(pool.clone());
    let (a, b) = (account(&pool, "a@example.com").await, account(&pool, "b@example.com").await);
    let entry = send(&store, &pool, &domain("again.xyz")).await;
    confirm(&store, entry, a).await.unwrap();
    store.revoke(entry, a, "appeal").await.unwrap();
    sqlx::query("update entries set status_changed_at = now() - interval '91 days' where id = $1")
        .bind(entry)
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(send(&store, &pool, &domain("again.xyz")).await, entry);
    assert!(store.queue(a).await.unwrap().iter().any(|i| i.id == entry));
    assert_eq!(confirm(&store, entry, a).await.unwrap(), Some(Status::Confirmed), "one look is one approval");
    assert_eq!(confirm(&store, entry, b).await.unwrap(), Some(Status::Verified));
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn illegal_content_consumers_heard_of_is_withdrawn_not_lost(pool: PgPool) {
    let store = Store::from_pool(pool.clone());
    let (a, b) = (account(&pool, "a@example.com").await, account(&pool, "b@example.com").await);
    let entry = send(&store, &pool, &domain("bad.xyz")).await;
    confirm(&store, entry, a).await.unwrap();
    store.claim(entry, b).await.unwrap();
    let decided = store.decide(entry, b, ActorKind::Human, Decision::Illegal).await.unwrap();
    assert_eq!(decided.status, None);
    let ops: Vec<String> =
        sqlx::query_scalar("select op::text from changes order by id").fetch_all(&pool).await.unwrap();
    assert_eq!(ops, ["upsert", "remove"]);
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn what_cannot_be_reviewed_cannot_be_held_or_confirmed(pool: PgPool) {
    let store = Store::from_pool(pool.clone());
    let a = account(&pool, "a@example.com").await;
    assert!(!store.claim(Uuid::now_v7(), a).await.unwrap(), "an unknown id is not an error");
    let rejected = listed(&pool, &domain("no.xyz"), Status::Rejected).await;
    assert!(!store.claim(rejected, a).await.unwrap());

    let picture = send(&store, &pool, &image("gone.png", Some(1))).await;
    assert!(matches!(confirm(&store, picture, a).await, Err(ReviewError::NoCopy)), "nobody saw it");

    let late = send(&store, &pool, &domain("late.xyz")).await;
    sqlx::query("insert into never_list (domain, reason) values ('late.xyz', 'added since')")
        .execute(&pool)
        .await
        .unwrap();
    assert!(matches!(confirm(&store, late, a).await, Err(ReviewError::Refused(_))));
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn a_shared_host_link_keeps_its_query_and_others_lose_it(pool: PgPool) {
    let store = Store::from_pool(pool.clone());
    account(&pool, "a@example.com").await;
    let drive = send(&store, &pool, &url("https://drive.google.com/open?usp=sharing&id=abc")).await;
    assert_eq!(value(&pool, drive).await, "drive.google.com/open?id=abc");
    let own = send(&store, &pool, &url("https://scam.xyz/c?u=123")).await;
    assert_eq!(value(&pool, own).await, "scam.xyz/c");
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn renewals_reach_consumers(pool: PgPool) {
    let store = Store::from_pool(pool.clone());
    let a = account(&pool, "a@example.com").await;
    let entry = send(&store, &pool, &domain("seen.xyz")).await;
    confirm(&store, entry, a).await.unwrap();
    assert_eq!(store.announce_renewals().await.unwrap(), 0);
    sqlx::query("update entries set announced_seen = now() - interval '8 days' where id = $1")
        .bind(entry)
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(store.announce_renewals().await.unwrap(), 1);
    assert_eq!(store.announce_renewals().await.unwrap(), 0, "once is enough");
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn an_unchanged_list_still_renews_what_it_names(pool: PgPool) {
    let store = Store::from_pool(pool.clone());
    let source = store.import_sources().await.unwrap().into_iter().next().unwrap();
    let names = [ostrakon_domain::Domain::parse("dlscord-gift.com").unwrap()];
    store.import_domains(&source, &names).await.unwrap();
    store.record_import(&source.id, Ok((1, Some("v1")))).await.unwrap();
    sqlx::query("update entries set last_seen = now() - interval '80 days', first_seen = now() - interval '80 days'")
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(store.renew_listings(&source.id).await.unwrap(), 1);
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn a_reviewer_can_delete_their_account(pool: PgPool) {
    let store = Store::from_pool(pool.clone());
    let a = account(&pool, "a@example.com").await;
    let entry = send(&store, &pool, &domain("kept.xyz")).await;
    confirm(&store, entry, a).await.unwrap();
    store.delete_account(a).await.unwrap();
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn parallel_appeals_stop_at_three(pool: PgPool) {
    let store = Store::from_pool(pool.clone());
    let entry = listed(&pool, &domain("appealed.xyz"), Status::Confirmed).await;
    let tasks: Vec<_> = (0..12u8)
        .map(|i| {
            let store = store.clone();
            tokio::spawn(async move {
                let hash = [i; 32];
                let appeal = NewAppeal {
                    entry,
                    account: None,
                    secret_hash: &hash,
                    proof: ostrakon_domain::AppealProof::None,
                    dns_token: None,
                    reason: "wrong",
                };
                store.create_appeal(appeal).await
            })
        })
        .collect();
    let mut filed = 0;
    for task in tasks {
        match task.await.unwrap() {
            Ok(_) => filed += 1,
            Err(e) => assert!(matches!(e, AppealError::TooMany), "{e}"),
        }
    }
    assert_eq!(filed, 3);
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn a_second_look_checks_the_host_lists_too(pool: PgPool) {
    let store = Store::from_pool(pool.clone());
    let (a, b) = (account(&pool, "a@example.com").await, account(&pool, "b@example.com").await);
    let entry = send(&store, &pool, &domain("later.xyz")).await;
    confirm(&store, entry, a).await.unwrap();
    sqlx::query("insert into never_list (domain, reason) values ('later.xyz', 'added since')")
        .execute(&pool)
        .await
        .unwrap();
    assert!(matches!(confirm(&store, entry, b).await, Err(ReviewError::Refused(_))));
}
