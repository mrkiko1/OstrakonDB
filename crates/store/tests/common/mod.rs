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
