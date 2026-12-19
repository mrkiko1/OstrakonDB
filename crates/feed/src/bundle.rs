//! A snapshot bundle: a zstd compressed tar of the entries, the compiled index, the licence, the
//! attribution and a signed manifest naming the SHA-256 of each. README.md describes it.

use std::fs::File;
use std::io::{BufWriter, Read, Seek, Write};
use std::path::Path;

use data_encoding::HEXLOWER;
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

use crate::FeedSigner;

/// The bundle's layout. Raised when a reader of the old one would misread the new.
pub const BUNDLE_FORMAT: u16 = 1;

const LICENSE: &str = include_str!("../../../LICENSE-DATA");
const ATTRIBUTION: &str = include_str!("../../../ATTRIBUTION.md");

pub(crate) struct Contents<'a> {
    pub seq: i64,
    pub entries: i64,
    pub created_at: OffsetDateTime,
    /// The entries as JSON Lines, in a file since there may be many.
    pub lines: &'a mut File,
    pub index: &'a [u8],
}

/// Writes the bundle to `out`.
pub(crate) fn write(out: &Path, signer: &FeedSigner, contents: Contents<'_>) -> std::io::Result<()> {
    let Contents { seq, entries, created_at, lines, index } = contents;
    let (mut hash, mut lines_len) = (Sha256::new(), 0u64);
    lines.rewind()?;
    let mut chunk = vec![0; 1 << 16];
    loop {
        let n = lines.read(&mut chunk)?;
        if n == 0 {
            break;
        }
        hash.update(&chunk[..n]);
        lines_len += n as u64;
    }
    lines.rewind()?;

    let named = |digest: &[u8], bytes: u64| json!({ "sha256": HEXLOWER.encode(digest), "bytes": bytes });
    let whole = |data: &[u8]| named(&Sha256::digest(data), data.len() as u64);
    let mut files = Map::new();
    files.insert("entries.jsonl".into(), named(&hash.finalize(), lines_len));
    files.insert("index.ostidx".into(), whole(index));
    files.insert("LICENSE-DATA".into(), whole(LICENSE.as_bytes()));
    files.insert("ATTRIBUTION.md".into(), whole(ATTRIBUTION.as_bytes()));
    let manifest = json!({
        "format": BUNDLE_FORMAT,
        "index_format": ostrakon_index::VERSION,
        "seq": seq,
        "entries": entries,
        "created_at": created_at.format(&Rfc3339).unwrap_or_default(),
        "key_id": signer.key_id(),
        "files": Value::Object(files),
    });
    let manifest = serde_json::to_vec_pretty(&manifest)?;
    let signature = signer.sign_bundle(&manifest);

    let mut tar = tar::Builder::new(zstd::Encoder::new(BufWriter::new(File::create(out)?), 9)?);
    let mtime = created_at.unix_timestamp().unsigned_abs();
    let mut add = |name: &str, len: u64, data: &mut dyn Read| {
        let mut header = tar::Header::new_gnu();
        header.set_size(len);
        header.set_mode(0o644);
        header.set_mtime(mtime);
        tar.append_data(&mut header, name, data)
    };
    add("manifest.json", manifest.len() as u64, &mut manifest.as_slice())?;
    add("manifest.sig", signature.len() as u64, &mut signature.as_bytes())?;
    add("LICENSE-DATA", LICENSE.len() as u64, &mut LICENSE.as_bytes())?;
    add("ATTRIBUTION.md", ATTRIBUTION.len() as u64, &mut ATTRIBUTION.as_bytes())?;
    add("entries.jsonl", lines_len, lines)?;
    add("index.ostidx", index.len() as u64, &mut &*index)?;
    let mut buffered = tar.into_inner()?.finish()?;
    buffered.flush()?;
    buffered.into_inner().map_err(std::io::IntoInnerError::into_error)?.sync_all()
}
