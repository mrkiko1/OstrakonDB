//! Intake: the host lists, the 90 day relist block, and when a review copy is kept.

mod common;

use common::{account, domain, image, key, url};
use ostrakon_domain::intake::Refusal;
use ostrakon_domain::{Category, Status};
use ostrakon_store::{IntakeError, NewEvidence, Source, Store, Submission};
use sqlx::PgPool;

fn evidence(name: &str) -> NewEvidence {
    NewEvidence {
        file_name: name.into(),
        sealed_key: vec![1; 72],
        media_type: "image/jpeg",
        text_read: None,
        qr_target: None,
    }
}

async fn send(
    store: &Store,
    subject: &ostrakon_domain::Subject,
    key: uuid::Uuid,
    e: Option<NewEvidence>,
) -> Result<ostrakon_store::Submitted, IntakeError> {
    store.submit(Submission { subject, category: Category::GiftPhishing, source: Source::Key(key), evidence: e }).await
}

#[expect(clippy::needless_pass_by_value, reason = "it takes the result straight from the call")]
fn refusal(r: Result<ostrakon_store::Submitted, IntakeError>) -> Option<Refusal> {
    match r {
        Err(IntakeError::Refused(r)) => Some(r),
        _ => None,
    }
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn host_lists_refuse_what_they_should(pool: PgPool) {
    let store = Store::from_pool(pool.clone());
    let k = key(&pool, account(&pool, "a@example.com").await, true).await;
    assert_eq!(refusal(send(&store, &domain("discord.com"), k, None).await), Some(Refusal::NeverListed));
    assert_eq!(refusal(send(&store, &domain("cdn.discordapp.com"), k, None).await), Some(Refusal::NeverListed));
    assert_eq!(refusal(send(&store, &url("https://discord.com/x"), k, None).await), Some(Refusal::NeverListed));
    assert_eq!(refusal(send(&store, &domain("sites.google.com"), k, None).await), Some(Refusal::SharedHost));
    // a link on a shared host is allowed, even though google.com itself is never listed
    assert!(send(&store, &url("https://sites.google.com/view/scam"), k, None).await.is_ok());
    assert!(send(&store, &domain("discord-gift.xyz"), k, None).await.is_ok());
    let rows: i64 = sqlx::query_scalar("select count(*) from entries").fetch_one(&pool).await.unwrap();
    assert_eq!(rows, 2, "refusals write nothing");
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn images_cannot_be_adult_bait(pool: PgPool) {
    let store = Store::from_pool(pool.clone());
    let k = key(&pool, account(&pool, "a@example.com").await, true).await;
    let subject = image("x.png", Some(7));
    let r = store
        .submit(Submission { subject: &subject, category: Category::AdultBait, source: Source::Key(k), evidence: None })
        .await;
    assert_eq!(refusal(r), Some(Refusal::AdultBaitImage));
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn one_review_copy_per_candidate(pool: PgPool) {
    let store = Store::from_pool(pool.clone());
    let k = key(&pool, account(&pool, "a@example.com").await, true).await;
    let subject = image("scam.png", Some(7));
    let first = send(&store, &subject, k, Some(evidence("00000000000000000000000000000001"))).await.unwrap();
    let again = send(&store, &subject, k, Some(evidence("00000000000000000000000000000002"))).await.unwrap();
    assert!(first.created && first.evidence_kept);
    assert!(!again.created && !again.evidence_kept, "the caller deletes the second file");
    sqlx::query("update entries set status = 'confirmed'").execute(&pool).await.unwrap();
    sqlx::query("delete from evidence").execute(&pool).await.unwrap();
    let published = send(&store, &subject, k, Some(evidence("00000000000000000000000000000003"))).await.unwrap();
    assert_eq!((published.status, published.evidence_kept), (Status::Confirmed, false));
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn revoked_entries_wait_ninety_days(pool: PgPool) {
    let store = Store::from_pool(pool.clone());
    let k = key(&pool, account(&pool, "a@example.com").await, true).await;
    let subject = domain("appealed.xyz");
    send(&store, &subject, k, None).await.unwrap();
    sqlx::query("update entries set status = 'revoked', status_changed_at = now() - interval '10 days'")
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(refusal(send(&store, &subject, k, None).await), Some(Refusal::RecentlyRevoked));
    sqlx::query("update entries set status_changed_at = now() - interval '91 days'").execute(&pool).await.unwrap();
    assert_eq!(send(&store, &subject, k, None).await.unwrap().status, Status::Candidate, "back to the queue");

    sqlx::query("update entries set status = 'rejected'").execute(&pool).await.unwrap();
    assert_eq!(send(&store, &subject, k, None).await.unwrap().status, Status::Rejected, "a rejection stands");
}
