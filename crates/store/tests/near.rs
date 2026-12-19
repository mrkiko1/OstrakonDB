mod common;

use common::{image, listed};
use ostrakon_domain::{DHash, Sha256, Status};
use ostrakon_store::{NEAR_LIMIT, Store};
use sqlx::PgPool;

/// High bit set, so the stored bigint is negative.
const HASH: u64 = 0xc3a1_f0e4_b2d0_9817;

/// One flipped bit in each of the first `bands` 16 bit bands.
const fn spread(bands: u32) -> u64 {
    let mut mask = 0;
    let mut i = 0;
    while i < bands {
        mask |= 1 << (16 * i + 5);
        i += 1;
    }
    mask
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn finds_copies_within_three_bits_and_no_further(pool: PgPool) {
    let store = Store::from_pool(pool.clone());
    let id = listed(&pool, &image("scam.png", Some(HASH)), Status::Confirmed).await;
    for (mask, found) in [(0, true), (0b111, true), (spread(3), true), (0b1111, false), (spread(4), false)] {
        let near = store.find_near(DHash(HASH ^ mask)).await.unwrap();
        assert_eq!(near.iter().any(|n| n.entry.id == id), found, "mask {mask:#x}");
        if found {
            assert_eq!(near[0].distance, mask.count_ones());
        }
    }
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn nearest_first_and_capped(pool: PgPool) {
    let store = Store::from_pool(pool.clone());
    for i in 0..15u64 {
        let mask = [0, 1, 0b11, 0b111][usize::try_from(i % 4).unwrap()] << (i % 8 * 3 + 40);
        listed(&pool, &image(&format!("copy{i}.png"), Some(HASH ^ mask)), Status::Confirmed).await;
    }
    let near = store.find_near(DHash(HASH)).await.unwrap();
    assert_eq!(near.len(), usize::try_from(NEAR_LIMIT).unwrap());
    assert!(near.windows(2).all(|w| w[0].distance <= w[1].distance));
    assert!(near.iter().all(|n| n.entry.dhash.unwrap().distance(DHash(HASH)) == n.distance));
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn flat_images_only_match_exactly(pool: PgPool) {
    let store = Store::from_pool(pool.clone());
    listed(&pool, &image("flat.png", None), Status::Confirmed).await;
    assert!(store.find_near(DHash(0)).await.unwrap().is_empty());
    assert!(store.find_image(Sha256::of(b"flat.png")).await.unwrap().is_some());
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn the_band_indexes_serve_the_search(pool: PgPool) {
    let mut conn = pool.acquire().await.unwrap();
    sqlx::query("set enable_seqscan = off").execute(&mut *conn).await.unwrap();
    let plan: Vec<String> = sqlx::query_scalar(
        "explain select id from entries where dhash is not null
            and (dhash_band(dhash, 0) = dhash_band($1, 0) or dhash_band(dhash, 1) = dhash_band($1, 1)
                or dhash_band(dhash, 2) = dhash_band($1, 2) or dhash_band(dhash, 3) = dhash_band($1, 3))",
    )
    .bind(1i64)
    .fetch_all(&mut *conn)
    .await
    .unwrap();
    let plan = plan.join("\n");
    for band in 0..4 {
        assert!(plan.contains(&format!("entries_dhash_band_{band}")), "{plan}");
    }
}
