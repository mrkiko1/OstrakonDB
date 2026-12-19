//! The worker process. Each job runs on its own timer, logs its failures and tries again next time:
//! one failing job never stops the others. Only one worker should run, and the publisher's lock makes
//! a second one harmless.

mod cleanup;
mod import;
mod publish;

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use ostrakon_feed::FeedSigner;
use ostrakon_store::Store;
use ostrakon_vault::EvidenceDir;
use tokio_util::sync::CancellationToken;

pub use import::{ImportError, parse_list, run_imports};

#[derive(Debug, Clone)]
pub struct Worker {
    pub store: Store,
    pub evidence: EvidenceDir,
    pub snapshot_dir: PathBuf,
    /// Signs snapshot bundles.
    pub signer: Arc<FeedSigner>,
    pub http: reqwest::Client,
}

impl Worker {
    /// Runs every job until `stop` is cancelled, then returns once the jobs have stopped.
    pub async fn run(self, stop: CancellationToken) {
        tokio::join!(
            every(&stop, Duration::from_secs(1), "publish", self.clone(), |w| async move {
                publish::publish(&w.store).await
            }),
            every(
                &stop,
                Duration::from_hours(1),
                "snapshot",
                self.clone(),
                |w| async move { publish::snapshot(&w).await }
            ),
            every(&stop, Duration::from_mins(1), "purge", self.clone(), |w| async move {
                cleanup::purge_evidence(&w).await
            }),
            every(&stop, Duration::from_hours(1), "expire", self.clone(), |w| async move {
                cleanup::expire(&w.store).await
            }),
            every(&stop, Duration::from_hours(1), "sweep", self.clone(), |w| async move { cleanup::sweep(&w).await }),
            every(
                &stop,
                Duration::from_mins(10),
                "alert",
                self.clone(),
                |w| async move { cleanup::alert(&w.store).await }
            ),
            every(&stop, Duration::from_hours(24), "import", self.clone(), |w| async move {
                import::run_imports(&w.store, &w.http).await.map(|_| ())
            }),
        );
        tracing::info!("worker stopped");
    }
}

type JobError = Box<dyn std::error::Error + Send + Sync>;

/// Runs `job` at once and then every `period`, skipping ticks missed while it ran.
async fn every<F, Fut>(stop: &CancellationToken, period: Duration, name: &'static str, worker: Worker, job: F)
where
    F: Fn(Worker) -> Fut,
    Fut: Future<Output = Result<(), JobError>>,
{
    let mut ticks = tokio::time::interval(period);
    ticks.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    loop {
        tokio::select! {
            () = stop.cancelled() => return,
            _ = ticks.tick() => {}
        }
        tokio::select! {
            () = stop.cancelled() => return,
            done = job(worker.clone()) => if let Err(e) = done {
                tracing::error!(job = name, error = %e, "job failed");
            },
        }
    }
}
