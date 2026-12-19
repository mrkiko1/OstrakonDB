mod common;

use common::{domain, image, listed, url};
use ostrakon_domain::{Category, Domain, Sha256, Status, Url};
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

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn only_published_entries_are_ever_found(pool: PgPool) {
    let store = Store::from_pool(pool.clone());
    let unpublished = [Status::Candidate, Status::Rejected, Status::Revoked, Status::Expired];
    for (i, status) in unpublished.into_iter().enumerate() {
        let name = format!("hidden{i}.com");
        listed(&pool, &domain(&name), status).await;
        listed(&pool, &url(&format!("https://{name}/x")), status).await;
        listed(&pool, &image(&name, Some(0xff)), status).await;
        assert_eq!(store.find_domain(&Domain::parse(&name).unwrap()).await.unwrap(), None, "{status}");
        assert_eq!(store.find_url(&Url::parse(&format!("http://{name}/x")).unwrap()).await.unwrap(), None);
        assert_eq!(store.find_image(Sha256::of(name.as_bytes())).await.unwrap(), None);
    }
    assert!(store.find_near(ostrakon_domain::DHash(0xff)).await.unwrap().is_empty());

    for status in Status::PUBLISHED {
        let name = format!("{status}.com");
        let id = listed(&pool, &domain(&name), status).await;
        let found = store.find_domain(&Domain::parse(&name).unwrap()).await.unwrap().unwrap();
        assert_eq!((found.id, found.status), (id, status));
    }
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn a_listed_domain_covers_its_subdomains(pool: PgPool) {
    let store = Store::from_pool(pool.clone());
    let parent = listed(&pool, &domain("scam.com"), Status::Confirmed).await;
    let child = listed(&pool, &domain("a.scam.com"), Status::Verified).await;
    let find = |s: &'static str| {
        let store = store.clone();
        async move { store.find_domain(&Domain::parse(s).unwrap()).await.unwrap().map(|e| e.id) }
    };
    assert_eq!(find("login.scam.com").await, Some(parent));
    assert_eq!(find("x.y.a.scam.com").await, Some(child), "the most specific listing wins");
    assert_eq!(find("scam.com.evil.net").await, None);
    assert_eq!(find("notscam.com").await, None);

    listed(&pool, &domain("scam.github.io"), Status::Confirmed).await;
    assert!(find("www.scam.github.io").await.is_some());
    assert_eq!(find("honest.github.io").await, None, "a private suffix keeps its users apart");
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn urls_and_images_match_exactly(pool: PgPool) {
    let store = Store::from_pool(pool.clone());
    let id = listed(&pool, &url("https://scam.com/gift?ref=1"), Status::Confirmed).await;
    let found = store.find_url(&Url::parse("http://Scam.com/gift#x").unwrap()).await.unwrap();
    assert_eq!(found.map(|e| e.id), Some(id));
    assert_eq!(store.find_url(&Url::parse("https://scam.com/gift/").unwrap()).await.unwrap(), None);
    assert_eq!(store.find_domain(&Domain::parse("scam.com").unwrap()).await.unwrap(), None);

    let id = listed(&pool, &image("scam.png", None), Status::Confirmed).await;
    let found = store.find_image(Sha256::of(b"scam.png")).await.unwrap().unwrap();
    assert_eq!((found.id, found.dhash, found.value), (id, None, None));
    assert_eq!(found.sha256, Some(Sha256::of(b"scam.png")));
}
