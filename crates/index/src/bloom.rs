//! A Bloom filter over the keys: most lookups are of things that are not listed, and those end here
//! without a search.

use crate::format::u64_at;

/// Bits per key and probes per key: about 1 in 120 unlisted keys gets past.
const BITS_PER_KEY: usize = 10;
pub(crate) const PROBES: u32 = 7;

/// The filter's size in bytes for `keys` keys: whole 64 bit words, never empty.
pub(crate) const fn bytes_for(keys: usize) -> usize {
    (keys * BITS_PER_KEY).div_ceil(64) * 8 + if keys == 0 { 8 } else { 0 }
}

/// The keys are SHA-256 digests, so their own bytes are already good hashes.
fn positions(key: &[u8; 32], probes: u32, bits: u64) -> impl Iterator<Item = u64> {
    let (first, step) = (u64_at(key, 0), u64_at(key, 8) | 1);
    (0..u64::from(probes)).map(move |i| first.wrapping_add(i.wrapping_mul(step)) % bits)
}

pub(crate) fn insert(filter: &mut [u8], key: &[u8; 32]) {
    let bits = filter.len() as u64 * 8;
    for p in positions(key, PROBES, bits) {
        filter[(p / 8) as usize] |= 1 << (p % 8);
    }
}

/// False means the key is certainly not there.
pub(crate) fn may_contain(filter: &[u8], probes: u32, key: &[u8; 32]) -> bool {
    let bits = filter.len() as u64 * 8;
    positions(key, probes, bits).all(|p| filter[(p / 8) as usize] & (1 << (p % 8)) != 0)
}
