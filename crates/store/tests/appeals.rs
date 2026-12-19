//! Appeals: only listed entries, read by secret, decided once; upholding revokes and sends a removal.

mod common;

use common::{account, domain, listed};
use ostrakon_domain::{AppealProof, AppealStatus, Status};
use ostrakon_store::{AppealError, NewAppeal, Store};
use sqlx::PgPool;

fn appeal(entry: uuid::Uuid, secret: &[u8]) -> NewAppeal<'_> {
    NewAppeal {
        entry,
        account: None,
        secret_hash: secret,
        proof: AppealProof::Dns,
        dns_token: Some("ostrakon-verify=x"),
        reason: "It is mine",
    }
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn only_listed_entries_can_be_appealed(pool: PgPool) {
    let store = Store::from_pool(pool.clone());
    let candidate = listed(&pool, &domain("candidate.xyz"), Status::Candidate).await;
    assert!(matches!(store.create_appeal(appeal(candidate, &[1; 32])).await, Err(AppealError::NotListed)));
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn upholding_revokes_and_sends_a_removal(pool: PgPool) {
    let store = Store::from_pool(pool.clone());
    let staff = account(&pool, "staff@example.com").await;
    let entry = listed(&pool, &domain("mine.xyz"), Status::Confirmed).await;
    let id = store.create_appeal(appeal(entry, &[2; 32])).await.unwrap();
    assert_eq!(store.appeal_by_secret(&[2; 32]).await.unwrap().map(|a| a.id), Some(id));
    assert!(store.appeal_by_secret(&[3; 32]).await.unwrap().is_none());
    assert_eq!(store.open_appeals().await.unwrap().len(), 1);
    assert!(store.entry(entry).await.unwrap().unwrap().status.is_published(), "an open appeal suspends nothing");

    store.decide_appeal(id, staff, true, "You were right.").await.unwrap();
    assert!(matches!(store.decide_appeal(id, staff, false, "again").await, Err(AppealError::AlreadyDecided)));
    assert_eq!(store.entry(entry).await.unwrap().unwrap().status, Status::Revoked);
    let removals: i64 =
        sqlx::query_scalar("select count(*) from changes where op = 'remove'").fetch_one(&pool).await.unwrap();
    assert_eq!(removals, 1);
    let view = store.appeal_by_secret(&[2; 32]).await.unwrap().unwrap();
    assert_eq!((view.status, view.reply.as_deref()), (AppealStatus::Upheld, Some("You were right.")));
    assert!(store.open_appeals().await.unwrap().is_empty());
}
