use std::io::{BufWriter, Read, Write};
use std::path::Path;

use ostrakon_index::build;
use ostrakon_store::Store;
use sha2::{Digest, Sha256};
use time::OffsetDateTime;

use crate::{FeedSigner, bundle, entry_object, record};

/// A snapshot written to disk and recorded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SnapshotFile {
    pub seq: i64,
    pub file_name: String,
    pub sha256: [u8; 32],
    pub bytes: i64,
    pub entries: i64,
}

type Error = Box<dyn std::error::Error + Send + Sync>;

/// Writes a signed bundle of every published entry and records it. The file gets its real name only
/// once it is complete. Runs blocking file writes: call it from the worker.
pub async fn write_snapshot(store: &Store, dir: &Path, signer: &FeedSigner) -> Result<SnapshotFile, Error> {
    let token = uuid::Uuid::now_v7().simple().to_string();
    let lines_path = dir.join(format!("{token}.lines.part"));
    let partial = dir.join(format!("{token}.part"));
    let file = std::fs::File::options().read(true).write(true).create_new(true).open(&lines_path)?;
    let mut lines = BufWriter::new(file);
    let mut records = Vec::new();
    let (seq, entries) = store
        .snapshot(|entry| {
            records.extend(record(entry));
            serde_json::to_writer(&mut lines, &entry_object(entry))?;
            lines.write_all(b"\n")
        })
        .await?;
    let mut lines = lines.into_inner().map_err(std::io::IntoInnerError::into_error)?;
    let index = build(records, seq.unsigned_abs());
    let contents =
        bundle::Contents { seq, entries, created_at: OffsetDateTime::now_utc(), lines: &mut lines, index: &index };
    bundle::write(&partial, signer, contents)?;
    std::fs::remove_file(&lines_path)?;

    let (mut hash, mut bytes) = (Sha256::new(), 0i64);
    let mut written = std::fs::File::open(&partial)?;
    let mut chunk = vec![0; 1 << 16];
    loop {
        let n = written.read(&mut chunk)?;
        if n == 0 {
            break;
        }
        hash.update(&chunk[..n]);
        bytes += i64::try_from(n)?;
    }
    let file_name = format!("snapshot-{seq}-{token}.tar.zst");
    std::fs::rename(&partial, dir.join(&file_name))?;
    let sha256: [u8; 32] = hash.finalize().into();
    store.add_snapshot(seq, &file_name, &sha256, bytes, entries).await?;
    Ok(SnapshotFile { seq, file_name, sha256, bytes, entries })
}
