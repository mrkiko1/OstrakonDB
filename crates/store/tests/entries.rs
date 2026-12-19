mod common;

use common::{domain, image, url};
use ostrakon_domain::Category;
use ostrakon_store::Store;
use sqlx::PgPool;

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn a_duplicate_merges_into_the_first(pool: PgPool) {
    let store = Store::from_pool(pool.clone());
    let first = store.insert_candidate(&domain("scam.com"), Category::Crypto).await.unwrap();
    let again = store.insert_candidate(&domain("SCAM.com."), Category::Casino).await.unwrap();
    assert!(first.created);
    assert!(!again.created);
    assert_eq!(first.id, again.id);

    let img = image("a.png", Some(1));
    let first = store.insert_candidate(&img, Category::Spam).await.unwrap();
    assert_eq!(
        store.insert_candidate(&img, Category::Spam).await.unwrap(),
        ostrakon_store::Added { created: false, ..first }
    );

    // the same text as a domain and as a URL host are different entries
    store.insert_candidate(&url("https://scam.com/"), Category::Crypto).await.unwrap();
    let rows: i64 = sqlx::query_scalar("select count(*) from entries").fetch_one(&pool).await.unwrap();
    assert_eq!(rows, 3);
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn parallel_duplicates_make_one_row(pool: PgPool) {
    let store = Store::from_pool(pool.clone());
    let subject = domain("race.com");
    let tasks: Vec<_> = (0..16)
        .map(|_| {
            let (store, subject) = (store.clone(), subject.clone());
            tokio::spawn(async move { store.insert_candidate(&subject, Category::Crypto).await.unwrap() })
        })
        .collect();
    let mut added = Vec::new();
    for t in tasks {
        added.push(t.await.unwrap());
    }
    assert_eq!(added.iter().filter(|a| a.created).count(), 1);
    assert!(added.iter().all(|a| a.id == added[0].id));
    let rows: i64 = sqlx::query_scalar("select count(*) from entries").fetch_one(&pool).await.unwrap();
    assert_eq!(rows, 1);
}
