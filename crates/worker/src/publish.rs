use ostrakon_store::Store;

use crate::{JobError, Worker};

/// Numbers waiting changes. The store holds the publisher lock while it does.
pub async fn publish(store: &Store) -> Result<(), JobError> {
    store.publish_pending(ostrakon_feed::render).await?;
    Ok(())
}

/// Writes a new snapshot when the feed moved since the last one, then forgets old ones.
pub async fn snapshot(w: &Worker) -> Result<(), JobError> {
    let (head, _) = w.store.feed_head().await?;
    let newest = w.store.snapshots().await?.first().map(|s| s.seq);
    if newest == Some(head) {
        return Ok(());
    }
    let written = ostrakon_feed::write_snapshot(&w.store, &w.snapshot_dir, &w.signer).await?;
    tracing::info!(seq = written.seq, entries = written.entries, bytes = written.bytes, "snapshot written");
    for old in w.store.prune_snapshots().await? {
        match tokio::fs::remove_file(w.snapshot_dir.join(&old)).await {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e.into()),
            _ => {}
        }
    }
    Ok(())
}
