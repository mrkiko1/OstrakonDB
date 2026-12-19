use std::net::IpAddr;
use std::sync::Arc;

use axum::extract::FromRef;
use ostrakon_limiter::KeyedLimiter;
use ostrakon_store::Store;
use ostrakon_vault::{EvidenceDir, Vault};
use ostrakon_web::{AllowedOrigin, TrustProxy};

#[derive(Debug, Clone)]
pub struct StaffConfig {
    /// The console's origin: the only one its state-changing requests are accepted from.
    pub console_origin: String,
    pub trust_proxy: bool,
}

#[derive(Debug, Clone)]
pub struct StaffState {
    pub store: Store,
    pub evidence: EvidenceDir,
    /// Seals TOTP secrets.
    pub vault: Arc<Vault>,
    pub config: Arc<StaffConfig>,
    /// Sign in and code attempts per address and per account.
    pub per_ip: Arc<KeyedLimiter<IpAddr>>,
    pub per_account: Arc<KeyedLimiter<String>>,
}

impl StaffState {
    #[must_use]
    pub fn new(store: Store, evidence: EvidenceDir, vault: Arc<Vault>, config: StaffConfig) -> Self {
        Self {
            store,
            evidence,
            vault,
            config: Arc::new(config),
            per_ip: Arc::new(KeyedLimiter::new(20, 10_000)),
            per_account: Arc::new(KeyedLimiter::new(5, 10_000)),
        }
    }
}

impl FromRef<StaffState> for TrustProxy {
    fn from_ref(state: &StaffState) -> Self {
        Self(state.config.trust_proxy)
    }
}

impl FromRef<StaffState> for AllowedOrigin {
    fn from_ref(state: &StaffState) -> Self {
        Self(state.config.console_origin.clone())
    }
}
