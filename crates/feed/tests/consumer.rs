//! A consumer that loads a snapshot and applies the changes after it ends with exactly the published
//! entries, through confirmations, a second review, revocation and expiry.

use std::collections::BTreeMap;

use ostrakon_domain::{ActorKind, Category, Domain, Subject};
use ostrakon_store::{Decision, Store};
use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

/// What a consumer keeps: entry id to its last line.
#[derive(Default)]
struct Consumer {
    entries: BTreeMap<String, Value>,
    seq: i64,
}

impl Consumer {
    async fn sync(&mut self, store: &Store) {
        loop {
            let lines = store.changes_after(self.seq).await.unwrap();
            if lines.is_empty() {
                return;
            }
            for (seq, line) in lines {
                assert_eq!(seq, self.seq + 1, "numbers arrive without gaps");
                self.seq = seq;
                let id = line["id"].as_str().unwrap().to_owned();
                match line["op"].as_str().unwrap() {
                    "upsert" => self.entries.insert(id, line),
                    _ => self.entries.remove(&id),
                };
            }
        }
    }
}

async fn published(store: &Store) -> BTreeMap<String, String> {
    let mut all = BTreeMap::new();
    store
        .snapshot(|e| {
            all.insert(e.id.to_string(), e.status.to_string());
            Ok(())
        })
        .await
        .unwrap();
    all
}

async fn reviewed(store: &Store, pool: &PgPool, name: &str, reviewer: Uuid) -> Uuid {
    let id = store.insert_candidate(&Subject::Domain(Domain::parse(name).unwrap()), Category::Crypto).await.unwrap().id;
    sqlx::query("insert into submissions (entry_id) values ($1)").bind(id).execute(pool).await.unwrap();
    store.claim(id, reviewer).await.unwrap();
    store.decide(id, reviewer, ActorKind::Human, Decision::Confirm(Category::Crypto)).await.unwrap();
    id
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn a_consumer_stays_in_sync(pool: PgPool) {
    let store = Store::from_pool(pool.clone());
    let mut people = Vec::new();
    for email in ["a@example.com", "b@example.com"] {
        let id: Uuid = sqlx::query_scalar("insert into accounts (email, password_hash) values ($1, 'x') returning id")
            .bind(email)
            .fetch_one(&pool)
            .await
            .unwrap();
        people.push(id);
    }
    let (a, b) = (people[0], people[1]);
    let mut consumer = Consumer::default();

    let first = reviewed(&store, &pool, "one.xyz", a).await;
    let second = reviewed(&store, &pool, "two.xyz", a).await;
    store.publish_pending(ostrakon_feed::render).await.unwrap();
    consumer.sync(&store).await;
    assert_eq!(consumer.entries.len(), 2);

    // a second review upgrades, a revocation removes, an expiry removes
    store.claim(first, b).await.unwrap();
    store.decide(first, b, ActorKind::Human, Decision::Confirm(Category::Crypto)).await.unwrap();
    store.revoke(second, a, "appeal upheld").await.unwrap();
    let third = reviewed(&store, &pool, "three.xyz", a).await;
    sqlx::query("update entries set first_seen = now() - interval '100 days', last_seen = now() - interval '100 days' where id = $1")
        .bind(third)
        .execute(&pool)
        .await
        .unwrap();
    store.expire_stale().await.unwrap();
    store.publish_pending(ostrakon_feed::render).await.unwrap();
    consumer.sync(&store).await;

    let mirror: BTreeMap<String, String> =
        consumer.entries.iter().map(|(id, line)| (id.clone(), line["tier"].as_str().unwrap().to_owned())).collect();
    assert_eq!(mirror, published(&store).await);
    assert_eq!(mirror.get(&first.to_string()).map(String::as_str), Some("verified"));
}
