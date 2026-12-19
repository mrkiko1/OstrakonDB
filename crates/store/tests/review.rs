//! Review: holds, tiers, the copy's deletion, illegal content, and the queue's contents.

mod common;

use common::{account, domain, image, key};
use ostrakon_domain::{ActorKind, Category, Status};
use ostrakon_store::{Decision, NewEvidence, ReviewError, Source, Store, Submission};
use sqlx::PgPool;
use uuid::Uuid;

async fn submitted(store: &Store, subject: &ostrakon_domain::Subject, key: Uuid, file: Option<&str>) -> Uuid {
    let evidence = file.map(|f| NewEvidence {
        file_name: f.into(),
        sealed_key: vec![1; 72],
        media_type: "image/jpeg",
        text_read: None,
        qr_target: None,
    });
    store
        .submit(Submission { subject, category: Category::Crypto, source: Source::Key(key), evidence })
        .await
        .unwrap()
        .entry_id
}

async fn reviewer(pool: &PgPool, email: &str) -> Uuid {
    let id = account(pool, email).await;
    sqlx::query("insert into staff (account_id, role) values ($1, 'reviewer')").bind(id).execute(pool).await.unwrap();
    id
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn deciding_needs_the_hold_and_the_copy_goes_with_any_decision(pool: PgPool) {
    let store = Store::from_pool(pool.clone());
    let k = key(&pool, account(&pool, "bot@example.com").await, true).await;
    let (a, b) = (reviewer(&pool, "a@example.com").await, reviewer(&pool, "b@example.com").await);
    let entry = submitted(&store, &image("scam.png", Some(9)), k, Some("0000000000000000000000000000000a")).await;

    assert!(matches!(store.decide(entry, a, ActorKind::Human, Decision::Reject).await, Err(ReviewError::NotHeld)));
    assert!(store.claim(entry, a).await.unwrap());
    assert!(!store.claim(entry, b).await.unwrap(), "held by a");
    assert!(matches!(store.decide(entry, b, ActorKind::Human, Decision::Reject).await, Err(ReviewError::NotHeld)));
    assert!(matches!(
        store.decide(entry, a, ActorKind::Human, Decision::Confirm(Category::AdultBait)).await,
        Err(ReviewError::AdultBaitImage)
    ));

    let done = store.decide(entry, a, ActorKind::Human, Decision::Confirm(Category::Casino)).await.unwrap();
    assert_eq!(done.status, Some(Status::Confirmed));
    assert_eq!(done.deleted_file.as_deref(), Some("0000000000000000000000000000000a"));
    assert!(store.evidence_of(entry).await.unwrap().is_none());
    let changes: i64 = sqlx::query_scalar("select count(*) from changes where entry_id = $1")
        .bind(entry)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(changes, 1);
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn two_reviewers_make_a_domain_verified(pool: PgPool) {
    let store = Store::from_pool(pool.clone());
    let k = key(&pool, account(&pool, "bot@example.com").await, true).await;
    let (a, b) = (reviewer(&pool, "a@example.com").await, reviewer(&pool, "b@example.com").await);
    let entry = submitted(&store, &domain("scam.xyz"), k, None).await;
    store.claim(entry, a).await.unwrap();
    store.decide(entry, a, ActorKind::Human, Decision::Confirm(Category::Crypto)).await.unwrap();

    assert!(store.queue(a).await.unwrap().is_empty(), "nobody gives their own second look");
    assert_eq!(store.queue(b).await.unwrap()[0].id, entry);
    store.claim(entry, a).await.unwrap();
    assert!(matches!(
        store.decide(entry, a, ActorKind::Human, Decision::Confirm(Category::Crypto)).await,
        Err(ReviewError::AlreadyDecided)
    ));
    sqlx::query("delete from claims").execute(&pool).await.unwrap();
    store.claim(entry, b).await.unwrap();
    let done = store.decide(entry, b, ActorKind::Human, Decision::Confirm(Category::Crypto)).await.unwrap();
    assert_eq!(done.status, Some(Status::Verified));
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn agents_never_count_toward_a_tier(pool: PgPool) {
    let store = Store::from_pool(pool.clone());
    let k = key(&pool, account(&pool, "bot@example.com").await, true).await;
    let (agent, human) = (reviewer(&pool, "agent@example.com").await, reviewer(&pool, "h@example.com").await);
    let entry = submitted(&store, &domain("scam.xyz"), k, None).await;
    store.claim(entry, agent).await.unwrap();
    let done = store.decide(entry, agent, ActorKind::Agent, Decision::Confirm(Category::Crypto)).await.unwrap();
    assert_eq!(done.status, Some(Status::Candidate), "an agent alone publishes nothing");
    let changes: i64 = sqlx::query_scalar("select count(*) from changes").fetch_one(&pool).await.unwrap();
    assert_eq!(changes, 0, "nothing reaches the feed");
    store.claim(entry, human).await.unwrap();
    let done = store.decide(entry, human, ActorKind::Human, Decision::Confirm(Category::Crypto)).await.unwrap();
    assert_eq!(done.status, Some(Status::Confirmed));
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn illegal_content_leaves_only_an_audit_line_without_the_hash(pool: PgPool) {
    let store = Store::from_pool(pool.clone());
    let k = key(&pool, account(&pool, "bot@example.com").await, true).await;
    let a = reviewer(&pool, "a@example.com").await;
    let entry = submitted(&store, &image("bad.png", Some(3)), k, Some("0000000000000000000000000000000b")).await;
    store.claim(entry, a).await.unwrap();
    let done = store.decide(entry, a, ActorKind::Human, Decision::Illegal).await.unwrap();
    assert_eq!((done.status, done.deleted_file.as_deref()), (None, Some("0000000000000000000000000000000b")));
    assert!(store.entry(entry).await.unwrap().is_none());
    let line: (String, Option<String>, String) =
        sqlx::query_as("select action, target, detail::text from audit_log").fetch_one(&pool).await.unwrap();
    assert_eq!(line.0, "entry.illegal");
    assert_eq!(line.1, None, "not even the entry id");
    let sha = ostrakon_domain::Sha256::of(b"bad.png").to_string();
    assert!(!line.2.contains(&sha));
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn the_queue_holds_only_what_can_be_reviewed(pool: PgPool) {
    let store = Store::from_pool(pool.clone());
    let k = key(&pool, account(&pool, "bot@example.com").await, true).await;
    let a = reviewer(&pool, "a@example.com").await;
    // imported and never sent by a bot: dormant
    let dormant = store.insert_candidate(&domain("dormant.xyz"), Category::Crypto).await.unwrap().id;
    sqlx::query("insert into submissions (entry_id, import_source_id) values ($1, 'phishing-database')")
        .bind(dormant)
        .execute(&pool)
        .await
        .unwrap();
    // an image whose copy is gone waits until it is sent again
    let no_copy = submitted(&store, &image("gone.png", Some(5)), k, None).await;
    let sent = submitted(&store, &domain("sent.xyz"), k, None).await;
    let soon = submitted(&store, &image("soon.png", Some(6)), k, Some("0000000000000000000000000000000c")).await;
    let ids: Vec<Uuid> = store.queue(a).await.unwrap().iter().map(|q| q.id).collect();
    assert_eq!(ids, [soon, sent], "images with a deadline first");
    assert!(!ids.contains(&dormant) && !ids.contains(&no_copy));
    assert_eq!(store.review_stats().await.unwrap().waiting, 2);
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn parallel_claims_give_one_holder(pool: PgPool) {
    let store = Store::from_pool(pool.clone());
    let k = key(&pool, account(&pool, "bot@example.com").await, true).await;
    let entry = submitted(&store, &domain("race.xyz"), k, None).await;
    let mut reviewers = Vec::new();
    for i in 0..8 {
        reviewers.push(reviewer(&pool, &format!("r{i}@example.com")).await);
    }
    let tasks: Vec<_> = reviewers
        .iter()
        .map(|&r| {
            let store = store.clone();
            tokio::spawn(async move { store.claim(entry, r).await.unwrap() })
        })
        .collect();
    let mut held = 0;
    for t in tasks {
        held += usize::from(t.await.unwrap());
    }
    assert_eq!(held, 1);
}
