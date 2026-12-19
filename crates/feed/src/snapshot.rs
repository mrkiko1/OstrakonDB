use std::io::{BufWriter, Write};
use std::path::Path;

use ostrakon_store::Store;
use sha2::{Digest, Sha256};

use crate::entry_object;

/// A snapshot written to disk and recorded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SnapshotFile {
    pub seq: i64,
    pub file_name: String,
    pub sha256: [u8; 32],
    pub bytes: i64,
    pub entries: i64,
}

/// Counts and hashes what passes through, so the file is read only once.
struct Hashing<W> {
    inner: W,
    hash: Sha256,
    bytes: u64,
}

impl<W: Write> Write for Hashing<W> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let n = self.inner.write(buf)?;
        self.hash.update(&buf[..n]);
        self.bytes += n as u64;
        Ok(n)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.inner.flush()
    }
}

/// Writes every published entry as JSON Lines, zstd compressed, and records the snapshot. The file
/// gets its real name only once it is complete. Runs blocking file writes: call it from the worker.
pub async fn write_snapshot(
    store: &Store,
    dir: &Path,
) -> Result<SnapshotFile, Box<dyn std::error::Error + Send + Sync>> {
    let token = uuid::Uuid::now_v7().simple().to_string();
    let partial = dir.join(format!("{token}.part"));
    let file = std::fs::File::create(&partial)?;
    let hashing = Hashing { inner: BufWriter::new(file), hash: Sha256::new(), bytes: 0 };
    let mut encoder = zstd::Encoder::new(hashing, 9)?;
    let (seq, entries) = store
        .snapshot(|entry| {
            serde_json::to_writer(&mut encoder, &entry_object(entry))?;
            encoder.write_all(b"\n")
        })
        .await?;
    let mut hashing = encoder.finish()?;
    hashing.flush()?;
    hashing.inner.into_inner().map_err(std::io::IntoInnerError::into_error)?.sync_all()?;
    let file_name = format!("snapshot-{seq}-{token}.jsonl.zst");
    std::fs::rename(&partial, dir.join(&file_name))?;
    let sha256: [u8; 32] = hashing.hash.finalize().into();
    let bytes = i64::try_from(hashing.bytes)?;
    store.add_snapshot(seq, &file_name, &sha256, bytes, entries).await?;
    Ok(SnapshotFile { seq, file_name, sha256, bytes, entries })
}
