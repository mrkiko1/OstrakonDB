//! Deleting what must not stay: images past 72 hours, entries past their lifetime, files a crash
//! left behind, spent sessions and links.

use std::collections::HashSet;
use std::time::{Duration, SystemTime};

use ostrakon_store::Store;

use crate::{JobError, Worker};

/// A file younger than this may still be on its way into the database.
const SETTLE: Duration = Duration::from_secs(3600);
/// Hours before deletion at which waiting images raise an alert.
const ALERT_HOURS: i32 = 6;

/// Deletes review copies past their deadline: the rows first, then the files.
pub async fn purge_evidence(w: &Worker) -> Result<(), JobError> {
    let due = w.store.take_due_evidence().await?;
    for file in &due {
        w.evidence.delete(file).await?;
    }
    if !due.is_empty() {
        tracing::info!(deleted = due.len(), "review copies past 72 hours deleted");
    }
    Ok(())
}

pub async fn expire(store: &Store) -> Result<(), JobError> {
    let renewed = store.announce_renewals().await?;
    if renewed > 0 {
        tracing::info!(renewed, "renewals sent to the feed");
    }
    let expired = store.expire_stale().await?;
    if expired > 0 {
        tracing::info!(expired, "entries expired");
    }
    store.prune_spent().await?;
    store.prune_deliveries().await?;
    Ok(())
}

/// Removes evidence files with no row, and unfinished files, once they are an hour old.
pub async fn sweep(w: &Worker) -> Result<(), JobError> {
    let known: HashSet<String> = w.store.evidence_files().await?.into_iter().collect();
    let now = SystemTime::now();
    for (name, modified) in w.evidence.list().await? {
        let old = now.duration_since(modified).unwrap_or_default() > SETTLE;
        if old && !known.contains(&name) {
            w.evidence.delete(&name).await?;
            tracing::warn!("removed a review copy left without a row");
        }
    }
    let mut dir = tokio::fs::read_dir(&w.snapshot_dir).await?;
    while let Some(item) = dir.next_entry().await? {
        let old = now.duration_since(item.metadata().await?.modified()?).unwrap_or_default() > SETTLE;
        if old && item.file_name().to_string_lossy().ends_with(".part") {
            tokio::fs::remove_file(item.path()).await?;
        }
    }
    Ok(())
}

/// Warns when images are close to being deleted unreviewed.
pub async fn alert(store: &Store) -> Result<(), JobError> {
    let due = store.evidence_due_within(ALERT_HOURS).await?;
    if due > 0 {
        tracing::warn!(
            alert = "review_deadline",
            images = due,
            hours = ALERT_HOURS,
            "images will be deleted unreviewed soon"
        );
    }
    Ok(())
}
