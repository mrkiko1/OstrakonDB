//! A consumer that loads a snapshot and applies the changes after it ends with exactly the published
//! entries, through confirmations, a second review, revocation and expiry.

use std::collections::BTreeMap;
use std::io::Read;

use ostrakon_domain::{ActorKind, Category, Domain, Subject};
use ostrakon_feed::FeedSigner;
use ostrakon_index::{Index, domain_key};
use ostrakon_store::{Decision, Store};
use serde_json::Value;
use sha2::{Digest, Sha256};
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

/// Splits a bundle into its files by name.
fn unpack(path: &std::path::Path) -> BTreeMap<String, Vec<u8>> {
    let file = zstd::Decoder::new(std::fs::File::open(path).unwrap()).unwrap();
    let mut tar = tar::Archive::new(file);
    tar.entries()
        .unwrap()
        .map(|entry| {
            let mut entry = entry.unwrap();
            let name = entry.path().unwrap().to_string_lossy().into_owned();
            let mut data = Vec::new();
            entry.read_to_end(&mut data).unwrap();
            (name, data)
        })
        .collect()
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn a_bundle_is_signed_licensed_and_whole(pool: PgPool) {
    let store = Store::from_pool(pool.clone());
    let reviewer: Uuid =
        sqlx::query_scalar("insert into accounts (email, password_hash) values ('a@example.com', 'x') returning id")
            .fetch_one(&pool)
            .await
            .unwrap();
    reviewed(&store, &pool, "one.xyz", reviewer).await;
    store.publish_pending(ostrakon_feed::render).await.unwrap();

    let dir = std::env::temp_dir().join(format!("ostrakon-bundle-{}", Uuid::now_v7()));
    std::fs::create_dir_all(&dir).unwrap();
    let signer = FeedSigner::new(&[5; 32]);
    let written = ostrakon_feed::write_snapshot(&store, &dir, &signer).await.unwrap();
    let files = unpack(&dir.join(&written.file_name));
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1, "nothing half written stays behind");

    let public: [u8; 32] = data_encoding::BASE64.decode(signer.public_key().as_bytes()).unwrap().try_into().unwrap();
    let signature = std::str::from_utf8(&files["manifest.sig"]).unwrap();
    ostrakon_feed::verify_bundle(&public, signature, &files["manifest.json"]).unwrap();
    assert!(ostrakon_feed::verify_bundle(&public, signature, b"{}").is_err());

    let manifest: Value = serde_json::from_slice(&files["manifest.json"]).unwrap();
    assert_eq!(
        (manifest["format"].as_u64(), manifest["seq"].as_i64(), manifest["entries"].as_i64()),
        (Some(1), Some(1), Some(1))
    );
    for name in ["entries.jsonl", "index.ostidx", "LICENSE-DATA", "ATTRIBUTION.md"] {
        let digest = data_encoding::HEXLOWER.encode(&Sha256::digest(&files[name]));
        assert_eq!(manifest["files"][name]["sha256"], digest.as_str(), "{name}");
    }
    assert!(String::from_utf8_lossy(&files["LICENSE-DATA"]).contains("Attribution 4.0"));

    let index = Index::new(files["index.ostidx"].as_slice()).unwrap();
    assert_eq!((index.seq(), index.counts()), (1, [1, 0, 0]));
    assert!(index.get(&domain_key("one.xyz")).is_some());
    std::fs::remove_dir_all(dir).unwrap();
}
