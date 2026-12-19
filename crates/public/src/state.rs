use std::net::IpAddr;
use std::path::PathBuf;
use std::sync::Arc;

use axum::extract::FromRef;
use ostrakon_feed::{FeedSigner, current_index};
use ostrakon_index::{IndexError, Matcher};
use ostrakon_limiter::{AccountLimiter, KeyedLimiter};
use ostrakon_mail::Mailer;
use ostrakon_polar::Polar;
use ostrakon_resolve::Resolver;
use ostrakon_store::{KeyAuth, Store};
use ostrakon_vault::EvidenceDir;
use ostrakon_web::{AllowedOrigin, TrustProxy};
use tokio::sync::{Semaphore, broadcast};

/// Discord's OAuth application, for linking an account in settings.
#[derive(Clone)]
pub struct DiscordConfig {
    pub client_id: String,
    pub client_secret: String,
}

impl std::fmt::Debug for DiscordConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "DiscordConfig({})", self.client_id)
    }
}

/// What the public server is told at start.
#[derive(Debug, Clone)]
pub struct PublicConfig {
    /// The site's origin, such as `https://ostrakondb.com`: the only origin cookie routes accept, and
    /// the base of every link in mail.
    pub site_origin: String,
    pub snapshot_dir: PathBuf,
    pub trust_proxy: bool,
}

/// Everything a request handler can reach. Cheap to clone: all of it is shared.
#[derive(Debug, Clone)]
pub struct PublicState {
    pub store: Store,
    /// The compiled index every lookup is answered from.
    pub index: Arc<Matcher>,
    pub resolver: Arc<Resolver>,
    pub evidence: EvidenceDir,
    pub signer: Arc<FeedSigner>,
    pub mailer: Mailer,
    /// `None` until Polar is set up; checkout then answers that payments are not connected.
    pub polar: Option<Polar>,
    pub discord: Option<DiscordConfig>,
    pub config: Arc<PublicConfig>,
    pub limits: Arc<Limits>,
    /// Feed numbers as the publisher announces them, for the push streams.
    pub feed: broadcast::Sender<i64>,
    /// Cancelled on shutdown, which ends the push streams so the server can stop.
    pub shutdown: tokio_util::sync::CancellationToken,
}

#[derive(Debug, thiserror::Error)]
pub enum RefreshError {
    #[error(transparent)]
    Database(#[from] ostrakon_store::Error),
    #[error(transparent)]
    Index(#[from] IndexError),
    #[error(transparent)]
    Task(#[from] tokio::task::JoinError),
}

impl PublicState {
    /// Compiles what is published now and serves it.
    pub async fn refresh_index(&self) -> Result<(), RefreshError> {
        let bytes = current_index(&self.store).await?;
        let index = Arc::clone(&self.index);
        tokio::task::spawn_blocking(move || index.replace(&bytes)).await??;
        Ok(())
    }
}

/// Every in-memory limit the public server keeps.
#[derive(Debug)]
pub struct Limits {
    pub accounts: AccountLimiter,
    /// Anonymous searches, appeals and sign in steps per address.
    pub per_ip: KeyedLimiter<IpAddr>,
    /// Password checks per email address or account, against guessing from many addresses.
    pub per_email: KeyedLimiter<String>,
    /// Mails sent per account and purpose, so nobody can flood an inbox.
    pub mail: KeyedLimiter<String>,
    /// Passwords being hashed at once: each takes memory and a core.
    pub hashing: Semaphore,
    /// Images being decoded at once: each may take a few hundred megabytes.
    pub images: Semaphore,
    /// Keys recently looked up, so a busy key does not ask the database each time. Emptied when this
    /// process changes a key or a plan; a change made elsewhere shows within ten seconds.
    pub keys: moka::sync::Cache<[u8; 32], KeyAuth>,
    /// Keys whose last use was written in the last minute.
    pub touched: moka::sync::Cache<uuid::Uuid, ()>,
    /// Open push streams per account.
    pub streams: moka::sync::Cache<uuid::Uuid, Arc<std::sync::atomic::AtomicU32>>,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            accounts: AccountLimiter::default(),
            per_ip: KeyedLimiter::new(30, 100_000),
            per_email: KeyedLimiter::new(10, 100_000),
            mail: KeyedLimiter::per(5, std::time::Duration::from_secs(3600), 100_000),
            hashing: Semaphore::new(8),
            images: Semaphore::new(2),
            keys: moka::sync::Cache::builder()
                .max_capacity(100_000)
                .time_to_live(std::time::Duration::from_secs(10))
                .build(),
            touched: moka::sync::Cache::builder()
                .max_capacity(100_000)
                .time_to_live(std::time::Duration::from_secs(60))
                .build(),
            streams: moka::sync::Cache::builder().max_capacity(100_000).build(),
        }
    }
}

impl FromRef<PublicState> for TrustProxy {
    fn from_ref(state: &PublicState) -> Self {
        Self(state.config.trust_proxy)
    }
}

impl FromRef<PublicState> for AllowedOrigin {
    fn from_ref(state: &PublicState) -> Self {
        Self(state.config.site_origin.clone())
    }
}
