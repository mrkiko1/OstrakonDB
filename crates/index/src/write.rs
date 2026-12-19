use ostrakon_domain::EntryKind;

use crate::format::{BUCKETS, HEADER, MAGIC, TABLES, VERSION, at};
use crate::record::Record;
use crate::{bloom, mih};

/// The whole file for these entries, covering the feed up to `seq`.
#[must_use]
pub fn build(mut records: Vec<Record>, seq: u64) -> Vec<u8> {
    records.sort_unstable_by_key(|r| r.key);
    let hashed: Vec<(u32, &Record)> = (0u32..).zip(&records).filter(|(_, r)| r.dhash.is_some()).collect();

    let mut filter = vec![0; bloom::bytes_for(records.len())];
    for r in &records {
        bloom::insert(&mut filter, &r.key);
    }

    let mut out = vec![0; HEADER];
    out[..8].copy_from_slice(MAGIC);
    out[at::VERSION..at::VERSION + 2].copy_from_slice(&VERSION.to_le_bytes());
    let of = |kind| records.iter().filter(|r| r.kind == kind).count();
    for (place, value) in [
        (at::RECORDS, records.len()),
        (at::HASHED, hashed.len()),
        (at::BLOOM_K, bloom::PROBES as usize),
        (at::DOMAINS, of(EntryKind::Domain)),
        (at::URLS, of(EntryKind::Url)),
        (at::IMAGES, of(EntryKind::Image)),
    ] {
        out[place..place + 4].copy_from_slice(&u32::try_from(value).unwrap_or(u32::MAX).to_le_bytes());
    }
    out[at::BLOOM_BYTES..at::BLOOM_BYTES + 8].copy_from_slice(&(filter.len() as u64).to_le_bytes());
    out[at::SEQ..at::SEQ + 8].copy_from_slice(&seq.to_le_bytes());

    out.append(&mut filter);
    for r in &records {
        r.encode(&mut out);
    }
    for table in 0..TABLES {
        write_table(&mut out, table, &hashed);
    }
    out
}

/// A counting sort: the offsets of each chunk value's list, then the lists of record numbers.
fn write_table(out: &mut Vec<u8>, table: usize, hashed: &[(u32, &Record)]) {
    let bucket = |r: &Record| usize::from(r.dhash.map_or(0, |d| mih::chunk(d, table)));
    let mut offsets = vec![0u32; BUCKETS + 1];
    for (_, r) in hashed {
        offsets[bucket(r) + 1] += 1;
    }
    for i in 1..=BUCKETS {
        offsets[i] += offsets[i - 1];
    }
    let mut next = offsets.clone();
    let mut lists = vec![0u32; hashed.len()];
    for (number, r) in hashed {
        let slot = &mut next[bucket(r)];
        lists[*slot as usize] = *number;
        *slot += 1;
    }
    for value in offsets.into_iter().chain(lists) {
        out.extend_from_slice(&value.to_le_bytes());
    }
}
