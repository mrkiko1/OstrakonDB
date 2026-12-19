//! What each role starts, and how it stops: on Ctrl-C or SIGTERM every task finishes its work in
//! hand, unsaved usage is written, and the process exits.

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use ostrakon_feed::{FeedSigner, current_index};
use ostrakon_index::Matcher;
use ostrakon_mail::Mailer;
use ostrakon_polar::{Polar, PolarConfig};
use ostrakon_public::{DiscordConfig, Limits, PublicConfig, PublicState};
use ostrakon_resolve::Resolver;
use ostrakon_staff::{StaffConfig, StaffState};
use ostrakon_store::{Store, UsageRow};
use ostrakon_vault::{EvidenceDir, Vault};
use ostrakon_web::{serve, shutdown_signal};
use ostrakon_worker::Worker;
use tokio::sync::broadcast;
use tokio_util::sync::CancellationToken;
use tower_http::services::{ServeDir, ServeFile};

use crate::config::{self, ConfigError};

type Error = Box<dyn std::error::Error + Send + Sync>;

/// How often counted lookups are written to Postgres. A crash loses at most this much counting.
const USAGE_FLUSH: Duration = Duration::from_secs(5);
const INDEX_AGE: Duration = Duration::from_secs(60);
const INDEX_SETTLE: Duration = Duration::from_millis(500);

pub async fn store() -> Result<Store, Error> {
    let connections = config::number("OSTRAKON_DB_CONNECTIONS", 10, 200)?;
    Ok(Store::connect(&config::secret_file("OSTRAKON_DATABASE_URL_FILE")?, connections).await?)
}

fn evidence() -> Result<(EvidenceDir, Arc<Vault>), Error> {
    let vault = Arc::new(Vault::from_file(&config::path("OSTRAKON_MASTER_KEY_FILE")?)?);
    let dir = config::path("OSTRAKON_EVIDENCE_DIR")?;
    std::fs::create_dir_all(&dir)?;
    Ok((EvidenceDir::new(dir, Arc::clone(&vault)), vault))
}

/// Serves a built app from `dir`, sending every unknown path to its index page.
fn with_app(router: Router, dir: Option<String>) -> Router {
    match dir {
        Some(dir) => {
            router.fallback_service(ServeDir::new(&dir).fallback(ServeFile::new(Path::new(&dir).join("index.html"))))
        }
        None => router,
    }
}

fn mailer() -> Result<Mailer, Error> {
    if let Some(dir) = config::optional("OSTRAKON_MAIL_DIR") {
        return Ok(Mailer::Folder(dir.into()));
    }
    Ok(Mailer::resend(config::secret_file("RESEND_API_KEY_FILE")?, config::required("OSTRAKON_MAIL_FROM")?)?)
}

/// Polar is optional until it is set up: with none of its keys, checkout says payments are not
/// connected. Some of them but not all is a mistake and stops the start.
fn polar() -> Result<Option<Polar>, Error> {
    let keys =
        ["POLAR_API", "POLAR_TOKEN_FILE", "POLAR_WEBHOOK_SECRET_FILE", "POLAR_MONTHLY_PRODUCT", "POLAR_YEARLY_PRODUCT"];
    let set = keys.iter().filter(|k| config::optional(k).is_some()).count();
    if set == 0 {
        return Ok(None);
    }
    if set < keys.len() {
        return Err(Box::new(ConfigError::Invalid("POLAR_*", "set all five Polar keys, or none".into())));
    }
    Ok(Some(Polar::new(PolarConfig {
        api: config::origin("POLAR_API")?,
        token: config::secret_file("POLAR_TOKEN_FILE")?,
        webhook_secret: config::secret_file("POLAR_WEBHOOK_SECRET_FILE")?,
        monthly_product: config::required("POLAR_MONTHLY_PRODUCT")?,
        yearly_product: config::required("POLAR_YEARLY_PRODUCT")?,
    })?))
}

fn discord() -> Result<Option<DiscordConfig>, Error> {
    match config::optional("DISCORD_CLIENT_ID") {
        None => Ok(None),
        Some(client_id) => {
            Ok(Some(DiscordConfig { client_id, client_secret: config::secret_file("DISCORD_CLIENT_SECRET_FILE")? }))
        }
    }
}

pub async fn public() -> Result<(), Error> {
    let store = store().await?;
    let (evidence, _) = evidence()?;
    let snapshot_dir = config::path("OSTRAKON_SNAPSHOT_DIR")?;
    std::fs::create_dir_all(&snapshot_dir)?;
    // the first index is compiled before the first request is taken
    let index = Matcher::create(snapshot_dir.join("live.ostidx"), &current_index(&store).await?)?;
    let stop = CancellationToken::new();
    let (feed, _) = broadcast::channel(64);
    let state = PublicState {
        store: store.clone(),
        index: Arc::new(index),
        resolver: Arc::new(Resolver::new()?),
        evidence,
        signer: Arc::new(FeedSigner::from_file(&config::path("OSTRAKON_FEED_KEY_FILE")?)?),
        mailer: mailer()?,
        polar: polar()?,
        discord: discord()?,
        config: Arc::new(PublicConfig {
            site_origin: config::origin("OSTRAKON_SITE_ORIGIN")?,
            snapshot_dir,
            trust_proxy: config::flag("OSTRAKON_TRUST_PROXY")?,
        }),
        limits: Arc::new(Limits::default()),
        feed: feed.clone(),
        shutdown: stop.clone(),
    };
    let listener = tokio::spawn(listen(store.clone(), feed, stop.clone()));
    let flusher = tokio::spawn(flush_usage(state.clone(), stop.clone()));
    let indexer = tokio::spawn(keep_index(state.clone(), stop.clone()));
    let router = with_app(ostrakon_public::router(state), config::optional("OSTRAKON_SITE_DIR"));
    let stopping = stop.clone();
    serve(config::addr("OSTRAKON_PUBLIC_ADDR", "127.0.0.1:8080")?, router, async move {
        shutdown_signal().await;
        stopping.cancel();
    })
    .await?;
    stop.cancel();
    listener.await?;
    flusher.await?;
    indexer.await?;
    Ok(())
}

/// Turns the publisher's notifications into wake-ups for the push streams, reconnecting after a
/// dropped connection.
async fn listen(store: Store, feed: broadcast::Sender<i64>, stop: CancellationToken) {
    while !stop.is_cancelled() {
        match store.feed_listener().await {
            Ok(mut listener) => loop {
                // whatever was published while nobody listened is picked up now
                let _ = feed.send(0);
                tokio::select! {
                    () = stop.cancelled() => return,
                    note = listener.recv() => match note {
                        Ok(n) => { let _ = feed.send(n.payload().parse().unwrap_or_default()); }
                        Err(e) => { tracing::warn!(error = %e, "feed listener dropped"); break; }
                    },
                }
            },
            Err(e) => tracing::warn!(error = %e, "feed listener could not connect"),
        }
        tokio::select! {
            () = stop.cancelled() => return,
            () = tokio::time::sleep(Duration::from_secs(5)) => {}
        }
    }
}

/// Recompiles the index when the feed moves, and every minute in case a notice was missed.
async fn keep_index(state: PublicState, stop: CancellationToken) {
    let mut moved = state.feed.subscribe();
    loop {
        tokio::select! {
            () = stop.cancelled() => return,
            _ = moved.recv() => {}
            () = tokio::time::sleep(INDEX_AGE) => {}
        }
        // a burst of changes makes one build
        tokio::time::sleep(INDEX_SETTLE).await;
        moved = moved.resubscribe();
        if let Err(e) = state.refresh_index().await {
            tracing::error!(error = %e, "index not rebuilt, still serving the last one");
        }
    }
}

/// Writes counted lookups every few seconds and once more when stopping.
async fn flush_usage(state: PublicState, stop: CancellationToken) {
    let mut ticks = tokio::time::interval(USAGE_FLUSH);
    loop {
        let last = tokio::select! {
            () = stop.cancelled() => true,
            _ = ticks.tick() => false,
        };
        let rows = state.limits.accounts.take_unsaved();
        let usage: Vec<UsageRow> =
            rows.iter().map(|&(account, day, lookups)| UsageRow { account, day, lookups }).collect();
        if let Err(e) = state.store.add_usage(&usage).await {
            tracing::error!(error = %e, "usage not saved, keeping it for the next try");
            state.limits.accounts.restore_unsaved(rows);
        }
        if last {
            return;
        }
    }
}

pub async fn staff() -> Result<(), Error> {
    let store = store().await?;
    let (evidence, vault) = evidence()?;
    let config = StaffConfig {
        console_origin: config::origin("OSTRAKON_CONSOLE_ORIGIN")?,
        trust_proxy: config::flag("OSTRAKON_TRUST_PROXY")?,
    };
    let router = with_app(
        ostrakon_staff::router(StaffState::new(store, evidence, vault, config)),
        config::optional("OSTRAKON_CONSOLE_DIR"),
    );
    serve(config::addr("OSTRAKON_STAFF_ADDR", "127.0.0.1:8081")?, router, shutdown_signal()).await?;
    Ok(())
}

pub async fn worker() -> Result<(), Error> {
    let store = store().await?;
    let (evidence, _) = evidence()?;
    let snapshot_dir = config::path("OSTRAKON_SNAPSHOT_DIR")?;
    std::fs::create_dir_all(&snapshot_dir)?;
    let signer = Arc::new(FeedSigner::from_file(&config::path("OSTRAKON_FEED_KEY_FILE")?)?);
    let http =
        reqwest::Client::builder().timeout(Duration::from_secs(120)).user_agent("OstrakonDB importer").build()?;
    let stop = CancellationToken::new();
    let run = tokio::spawn(Worker { store, evidence, snapshot_dir, signer, http }.run(stop.clone()));
    shutdown_signal().await;
    stop.cancel();
    run.await?;
    Ok(())
}
