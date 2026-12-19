//! Multi-index hashing. A dHash is four 16 bit chunks. Two hashes within `d` bits of each other have
//! at least one chunk within `d / 4` bits, so looking up each chunk and its close neighbours finds
//! every match without reading the rest.

use ostrakon_domain::DHash;

use crate::format::TABLES;

/// Chunk `table` of a hash, the lowest 16 bits first.
#[expect(clippy::cast_possible_truncation, reason = "a chunk is the low 16 bits after the shift")]
pub(crate) fn chunk(hash: DHash, table: usize) -> u16 {
    (hash.0 >> (16 * table)) as u16
}

/// Every chunk value within `radius` bits of `value`, `value` first. The radius is at most 2, which
/// covers distances up to 11.
pub(crate) fn neighbours(value: u16, radius: u32) -> impl Iterator<Item = u16> {
    let one = (0..16).filter(move |_| radius >= 1).map(move |i| value ^ (1 << i));
    let two =
        (0..16).filter(move |_| radius >= 2).flat_map(move |i| (i + 1..16).map(move |j| value ^ (1 << i) ^ (1 << j)));
    std::iter::once(value).chain(one).chain(two)
}

/// The radius each chunk must be searched with for a total distance of `max`.
pub(crate) const fn radius(max: u32) -> u32 {
    const _: () = assert!(TABLES == 4);
    max / 4
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neighbours_are_complete_and_distinct() {
        for (r, want) in [(0, 1), (1, 17), (2, 137)] {
            let mut all: Vec<u16> = neighbours(0xbeef, r).collect();
            assert!(all.iter().all(|n| (n ^ 0xbeef).count_ones() <= r));
            all.sort_unstable();
            all.dedup();
            assert_eq!(all.len(), want);
        }
    }
}
