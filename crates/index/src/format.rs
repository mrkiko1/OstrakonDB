//! The layout of the file, version 1. All numbers are little endian. README.md describes it.

pub(crate) const MAGIC: &[u8; 8] = b"OSTRKIDX";
/// Raised whenever a reader of the old layout would misread the new one.
pub const VERSION: u16 = 1;
pub(crate) const HEADER: usize = 64;
pub(crate) const RECORD: usize = 72;
pub(crate) const TABLES: usize = 4;
pub(crate) const BUCKETS: usize = 1 << 16;
/// One table's offsets: where each chunk value's list starts, and where the last one ends.
pub(crate) const OFFSETS: usize = (BUCKETS + 1) * 4;

/// Byte offsets inside the header.
pub(crate) mod at {
    pub const VERSION: usize = 8;
    pub const RECORDS: usize = 12;
    pub const HASHED: usize = 16;
    pub const BLOOM_K: usize = 20;
    pub const BLOOM_BYTES: usize = 24;
    pub const SEQ: usize = 32;
    pub const DOMAINS: usize = 40;
    pub const URLS: usize = 44;
    pub const IMAGES: usize = 48;
}

pub(crate) fn u32_at(bytes: &[u8], at: usize) -> u32 {
    let mut out = [0; 4];
    out.copy_from_slice(&bytes[at..at + 4]);
    u32::from_le_bytes(out)
}

pub(crate) fn u64_at(bytes: &[u8], at: usize) -> u64 {
    let mut out = [0; 8];
    out.copy_from_slice(&bytes[at..at + 8]);
    u64::from_le_bytes(out)
}
