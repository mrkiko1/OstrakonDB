//! The index answers as a full scan would, and refuses files it cannot trust.

use ostrakon_domain::{Category, DHash, Domain, EntryKind, Sha256, Status, Url};
use ostrakon_index::{Index, IndexError, Matcher, Record, build, domain_key, url_key};
use time::macros::date;

fn record(key: [u8; 32], kind: EntryKind, dhash: Option<DHash>) -> Record {
    let mut id = [0; 16];
    id.copy_from_slice(&key[..16]);
    Record {
        key,
        id,
        dhash,
        first_seen: date!(2026 - 01 - 02),
        last_seen: date!(2026 - 03 - 04),
        expires: date!(2026 - 06 - 02),
        kind,
        category: Category::Malware,
        tier: Status::Verified,
    }
}

/// A repeatable stream of well mixed numbers.
fn noise(seed: u64) -> u64 {
    let mut x = seed.wrapping_add(0x9e37_79b9_7f4a_7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

fn images() -> Vec<Record> {
    let base = noise(1);
    (0..4000u64)
        .map(|i| {
            // half are random, half sit a few bits from one hash so every distance occurs
            let hash = if i % 2 == 0 {
                noise(i + 100)
            } else {
                (0..i % 13).fold(base, |h, k| h ^ (1 << (noise(i * 31 + k) % 64)))
            };
            record(Sha256::of(&i.to_le_bytes()).0, EntryKind::Image, Some(DHash(hash)))
        })
        .collect()
}

#[test]
fn near_search_equals_a_full_scan_at_every_distance() {
    let records = images();
    let index = Index::new(build(records.clone(), 7)).unwrap();
    for query in [DHash(noise(1)), DHash(noise(100)), DHash(noise(1) ^ 0b1011), DHash(0)] {
        for max in 0..=10 {
            let mut want: Vec<(u32, [u8; 16])> = records
                .iter()
                .filter_map(|r| Some((r.dhash?.distance(query), r.id)))
                .filter(|(d, _)| *d <= max)
                .collect();
            want.sort_unstable();
            let got: Vec<(u32, [u8; 16])> =
                index.near(query, max, usize::MAX).iter().map(|n| (n.distance, n.record.id)).collect();
            assert_eq!(got, want, "{query} within {max}");
        }
    }
}

#[test]
fn every_key_is_found_as_written_and_no_other() {
    let records = vec![
        record(domain_key("scam.xyz"), EntryKind::Domain, None),
        record(url_key("drive.google.com/open?id=1"), EntryKind::Url, None),
        record(Sha256::of(b"file").0, EntryKind::Image, None),
    ];
    let index = Index::new(build(records.clone(), 3)).unwrap();
    for r in &records {
        assert_eq!(index.get(&r.key), Some(*r));
    }
    assert_eq!((index.seq(), index.counts()), (3, [1, 1, 1]));
    for i in 0..10_000u32 {
        assert_eq!(index.get(&domain_key(&format!("no{i}.xyz"))), None);
    }
    assert!(Index::new(build(Vec::new(), 0)).unwrap().get(&records[0].key).is_none());
}

#[test]
fn damaged_and_foreign_files_are_refused() {
    let good = build(images(), 1);
    for cut in [0, 10, 64, good.len() - 1] {
        assert!(Index::new(&good[..cut]).is_err(), "{cut}");
    }
    let mut newer = good.clone();
    newer[8] = 2;
    assert!(matches!(Index::new(newer), Err(IndexError::Version(2))));
    let mut huge = good.clone();
    huge[12..16].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(matches!(Index::new(huge), Err(IndexError::Damaged)));
    // garbage inside the tables gives no matches rather than a crash
    let mut bent = good;
    let tail = bent.len() - 200_000;
    bent[tail..].fill(0xff);
    let _ = Index::new(bent).unwrap().near(DHash(u64::MAX), 10, 10);
}

#[test]
fn the_matcher_swaps_whole_files_and_walks_parent_domains() {
    let path = std::env::temp_dir().join(format!("ostrakon-index-{}.ostidx", std::process::id()));
    let matcher = Matcher::create(path.clone(), &build(Vec::new(), 0)).unwrap();
    let host = Domain::parse("login.scam.xyz").unwrap();
    assert!(matcher.find_domain(&host).is_none());
    let old = matcher.current();
    let listed = vec![record(domain_key("scam.xyz"), EntryKind::Domain, None)];
    matcher.replace(&build(listed, 1)).unwrap();
    assert_eq!(matcher.find_domain(&host).map(|(_, name)| name), Some("scam.xyz"));
    assert!(matcher.find_url(&Url::parse("https://scam.xyz/a").unwrap()).is_none());
    assert_eq!((old.seq(), matcher.current().seq()), (0, 1), "a reader keeps the file it opened");
    std::fs::remove_file(path).unwrap();
}
