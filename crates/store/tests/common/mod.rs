#![allow(dead_code, reason = "each test file uses a different part")]

use ostrakon_domain::{Category, DHash, Domain, ImageHashes, Sha256, Status, Subject, Url};
use ostrakon_store::Store;
use sqlx::PgPool;
use uuid::Uuid;

pub fn domain(s: &str) -> Subject {
    Subject::Domain(Domain::parse(s).unwrap())
}

pub fn url(s: &str) -> Subject {
    Subject::Url(Url::parse(s).unwrap())
}

/// An image whose file hash is derived from `name`, with the given near hash.
pub fn image(name: &str, dhash: Option<u64>) -> Subject {
    Subject::Image(ImageHashes { sha256: Sha256::of(name.as_bytes()), dhash: dhash.map(DHash) })
}

/// Adds the subject as a candidate and moves it straight to `status`, as review will.
pub async fn listed(pool: &PgPool, subject: &Subject, status: Status) -> Uuid {
    let store = Store::from_pool(pool.clone());
    let id = store.insert_candidate(subject, Category::Crypto).await.unwrap().id;
    sqlx::query("update entries set status = $1 where id = $2").bind(status).bind(id).execute(pool).await.unwrap();
    id
}

/// A confirmed account with a throwaway password hash.
pub async fn account(pool: &PgPool, email: &str) -> Uuid {
    sqlx::query_scalar(
        "insert into accounts (email, password_hash, email_confirmed_at) values ($1, 'x', now()) returning id",
    )
    .bind(email)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// A key for the account, approved to submit when `submits`.
pub async fn key(pool: &PgPool, account: Uuid, submits: bool) -> Uuid {
    let secret: Vec<u8> = Uuid::now_v7().as_bytes().repeat(2);
    sqlx::query_scalar(
        "insert into api_keys (account_id, name, secret_hash, hint, submit_approved_at)
        values ($1, 'bot', $2, 'abcd', case when $3 then now() end) returning id",
    )
    .bind(account)
    .bind(secret)
    .bind(submits)
    .fetch_one(pool)
    .await
    .unwrap()
}
