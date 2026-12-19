use std::path::Path;

use memmap2::Mmap;
use ostrakon_domain::DHash;

use crate::format::{HEADER, MAGIC, OFFSETS, RECORD, TABLES, VERSION, at, u32_at, u64_at};
use crate::record::Record;
use crate::{bloom, mih};

#[derive(Debug, thiserror::Error)]
pub enum IndexError {
    #[error("the index could not be read: {0}")]
    Io(#[from] std::io::Error),
    #[error("this is not an OstrakonDB index")]
    Magic,
    #[error("the index is version {0}, and this reads version {VERSION}")]
    Version(u16),
    #[error("the index is cut off or damaged")]
    Damaged,
}

/// A listed image close to the one looked up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Near {
    pub record: Record,
    pub distance: u32,
}

/// An opened index over any bytes: a mapped file on the server, a buffer in a test.
pub struct Index<B> {
    bytes: B,
    records: usize,
    hashed: usize,
    bloom: usize,
}

impl<B> std::fmt::Debug for Index<B> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Index({} records)", self.records)
    }
}

impl Index<Mmap> {
    /// Maps a file. The file must never be changed afterwards, only replaced by another under the
    /// same name, as `Matcher::replace` does.
    pub fn open(path: &Path) -> Result<Self, IndexError> {
        let file = std::fs::File::open(path)?;
        #[expect(
            unsafe_code,
            reason = "mapping is sound while nobody writes the file, and ours are written once then renamed"
        )]
        // SAFETY: index files are written under a temporary name, renamed into place and never modified.
        let map = unsafe { Mmap::map(&file)? };
        Self::new(map)
    }
}

impl<B: AsRef<[u8]>> Index<B> {
    /// Checks the header and that every part is where it says, so no later read can fail.
    pub fn new(bytes: B) -> Result<Self, IndexError> {
        let b = bytes.as_ref();
        if b.len() < HEADER || &b[..8] != MAGIC {
            return Err(IndexError::Magic);
        }
        let version = u16::from_le_bytes([b[at::VERSION], b[at::VERSION + 1]]);
        if version != VERSION {
            return Err(IndexError::Version(version));
        }
        let records = u32_at(b, at::RECORDS) as usize;
        let hashed = u32_at(b, at::HASHED) as usize;
        let bloom = usize::try_from(u64_at(b, at::BLOOM_BYTES)).map_err(|_| IndexError::Damaged)?;
        let want = records
            .checked_mul(RECORD)
            .and_then(|r| r.checked_add(HEADER))
            .and_then(|r| r.checked_add(bloom))
            .and_then(|r| hashed.checked_mul(4)?.checked_add(OFFSETS)?.checked_mul(TABLES)?.checked_add(r));
        if bloom == 0 || hashed > records || want != Some(b.len()) {
            return Err(IndexError::Damaged);
        }
        Ok(Self { bytes, records, hashed, bloom })
    }

    fn all(&self) -> &[u8] {
        self.bytes.as_ref()
    }

    /// The feed number everything in here is current to.
    #[must_use]
    pub fn seq(&self) -> u64 {
        u64_at(self.all(), at::SEQ)
    }

    /// How many domains, links and images are listed.
    #[must_use]
    pub fn counts(&self) -> [u32; 3] {
        [at::DOMAINS, at::URLS, at::IMAGES].map(|place| u32_at(self.all(), place))
    }

    fn record_bytes(&self, i: usize) -> &[u8] {
        let start = HEADER + self.bloom + i * RECORD;
        &self.all()[start..start + RECORD]
    }

    /// The entry filed under exactly this key.
    #[must_use]
    pub fn get(&self, key: &[u8; 32]) -> Option<Record> {
        let filter = &self.all()[HEADER..HEADER + self.bloom];
        if !bloom::may_contain(filter, u32_at(self.all(), at::BLOOM_K), key) {
            return None;
        }
        let (mut low, mut high) = (0, self.records);
        while low < high {
            let mid = low + (high - low) / 2;
            match self.record_bytes(mid)[..32].cmp(key) {
                std::cmp::Ordering::Less => low = mid + 1,
                std::cmp::Ordering::Greater => high = mid,
                std::cmp::Ordering::Equal => return Record::decode(self.record_bytes(mid)),
            }
        }
        None
    }

    /// The record numbers filed under one chunk value.
    fn list(&self, table: usize, value: u16) -> impl Iterator<Item = usize> + '_ {
        let start = HEADER + self.bloom + self.records * RECORD + table * (OFFSETS + self.hashed * 4);
        let offset = |v: usize| (u32_at(self.all(), start + v * 4) as usize).min(self.hashed);
        let (from, to) = (offset(usize::from(value)), offset(usize::from(value) + 1));
        (from..to.max(from))
            .map(move |i| u32_at(self.all(), start + OFFSETS + i * 4) as usize)
            .filter(|&n| n < self.records)
    }

    /// Images within `max` bits of `hash`, nearest first, at most `limit`. `max` above 11 is
    /// searched as 11.
    #[must_use]
    pub fn near(&self, hash: DHash, max: u32, limit: usize) -> Vec<Near> {
        let max = max.min(11);
        let mut found: Vec<usize> = (0..TABLES)
            .flat_map(|t| mih::neighbours(mih::chunk(hash, t), mih::radius(max)).map(move |v| (t, v)))
            .flat_map(|(t, v)| self.list(t, v))
            .filter(|&n| DHash(u64_at(self.record_bytes(n), 48)).distance(hash) <= max)
            .collect();
        found.sort_unstable();
        found.dedup();
        let mut near: Vec<Near> = found
            .into_iter()
            .filter_map(|n| Record::decode(self.record_bytes(n)))
            .filter_map(|record| record.dhash.map(|d| Near { record, distance: d.distance(hash) }))
            .collect();
        near.sort_unstable_by_key(|n| (n.distance, n.record.id));
        near.truncate(limit);
        near
    }
}
