//! Imports: dormant candidates, no repeated submissions, renewal, and verification by an
//! independent list.

mod common;

use common::{account, domain, listed};
use ostrakon_domain::{ActorKind, Category, Domain, Status};
use ostrakon_store::{Decision, Store};
use sqlx::PgPool;

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn imports_file_dormant_candidates_once(pool: PgPool) {
    let store = Store::from_pool(pool.clone());
    let source = store.import_sources().await.unwrap().into_iter().find(|s| !s.independent).unwrap();
    let list: Vec<Domain> =
        ["scam-a.xyz", "scam-b.xyz", "discord.com"].iter().map(|d| Domain::parse(d).unwrap()).collect();
    let first = store.import_domains(&source, &list).await.unwrap();
    assert_eq!((first.listed, first.new, first.refused), (2, 2, 1));
    let again = store.import_domains(&source, &list).await.unwrap();
    assert_eq!(again.new, 0);
    let submissions: i64 = sqlx::query_scalar("select count(*) from submissions").fetch_one(&pool).await.unwrap();
    assert_eq!(submissions, 2, "a daily list adds no rows when nothing is new");
    let me = account(&pool, "r@example.com").await;
    assert!(store.queue(me).await.unwrap().is_empty(), "imports wait outside the queue");
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn an_independent_list_verifies_a_confirmed_entry(pool: PgPool) {
    let store = Store::from_pool(pool.clone());
    let reviewer = account(&pool, "r@example.com").await;
    let entry = listed(&pool, &domain("scam.xyz"), Status::Candidate).await;
    sqlx::query("insert into submissions (entry_id) values ($1)").bind(entry).execute(&pool).await.unwrap();
    store.claim(entry, reviewer).await.unwrap();
    store.decide(entry, reviewer, ActorKind::Human, Decision::Confirm(Category::Crypto)).await.unwrap();
    let independent = store.import_sources().await.unwrap().into_iter().find(|s| s.independent).unwrap();
    let count = store.import_domains(&independent, &[Domain::parse("scam.xyz").unwrap()]).await.unwrap();
    assert_eq!(count.verified, 1);
    assert_eq!(store.entry(entry).await.unwrap().unwrap().status, Status::Verified);
}
