//! The publisher: numbers in commit order, each change once, gap free, even with two publishers.

mod common;

use common::{domain, listed};
use ostrakon_domain::{ChangeOp, Status};
use ostrakon_store::{Pending, Store};
use serde_json::json;
use sqlx::PgPool;

fn render(seq: i64, p: &Pending) -> serde_json::Value {
    json!({ "seq": seq, "op": p.op, "id": p.entry.id.to_string(), "status": p.entry.status })
}

async fn queue_change(pool: &PgPool, entry: uuid::Uuid, op: ChangeOp) {
    sqlx::query("insert into changes (entry_id, op) values ($1, $2)").bind(entry).bind(op).execute(pool).await.unwrap();
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn changes_are_numbered_once_in_order(pool: PgPool) {
    let store = Store::from_pool(pool.clone());
    let a = listed(&pool, &domain("a.xyz"), Status::Confirmed).await;
    let b = listed(&pool, &domain("b.xyz"), Status::Confirmed).await;
    queue_change(&pool, a, ChangeOp::Upsert).await;
    queue_change(&pool, b, ChangeOp::Upsert).await;
    assert_eq!(store.publish_pending(render).await.unwrap(), Some(2));
    assert_eq!(store.publish_pending(render).await.unwrap(), Some(2), "nothing new, nothing numbered");
    queue_change(&pool, a, ChangeOp::Remove).await;
    store.publish_pending(render).await.unwrap();
    let lines = store.changes_after(0).await.unwrap();
    let seen: Vec<(i64, String)> =
        lines.iter().map(|(seq, line)| (*seq, line["id"].as_str().unwrap().to_owned())).collect();
    assert_eq!(seen, [(1, a.to_string()), (2, b.to_string()), (3, a.to_string())]);
    assert_eq!(store.changes_after(2).await.unwrap().len(), 1);
    assert_eq!(store.feed_head().await.unwrap().0, 3);
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn parallel_publishers_leave_no_gaps_or_repeats(pool: PgPool) {
    let store = Store::from_pool(pool.clone());
    let entry = listed(&pool, &domain("a.xyz"), Status::Confirmed).await;
    for _ in 0..300 {
        queue_change(&pool, entry, ChangeOp::Upsert).await;
    }
    let tasks: Vec<_> = (0..4)
        .map(|_| {
            let store = store.clone();
            tokio::spawn(async move {
                for _ in 0..20 {
                    store.publish_pending(render).await.unwrap();
                }
            })
        })
        .collect();
    for t in tasks {
        t.await.unwrap();
    }
    store.publish_pending(render).await.unwrap();
    let seqs: Vec<i64> = sqlx::query_scalar("select seq from changes order by id").fetch_all(&pool).await.unwrap();
    assert_eq!(seqs, (1..=300).collect::<Vec<_>>(), "numbers follow ids with no gap and no repeat");
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn a_snapshot_holds_only_published_entries(pool: PgPool) {
    let store = Store::from_pool(pool.clone());
    listed(&pool, &domain("live.xyz"), Status::Verified).await;
    listed(&pool, &domain("candidate.xyz"), Status::Candidate).await;
    listed(&pool, &domain("gone.xyz"), Status::Revoked).await;
    let mut seen = Vec::new();
    let (_, count) = store
        .snapshot(|e| {
            seen.push(e.value.clone().unwrap());
            Ok(())
        })
        .await
        .unwrap();
    assert_eq!((count, seen), (1, vec!["live.xyz".to_owned()]));
}
