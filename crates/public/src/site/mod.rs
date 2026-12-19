//! `/site`: what the site's pages call, signed in with a session cookie. Anonymous routes are
//! limited per address.

pub mod account;
pub mod appeals;
pub mod billing;
pub mod discord;
pub mod keys;
pub mod search;
pub mod session;
pub mod usage;

use ostrakon_web::{ApiError, ClientIp};

use crate::PublicState;

/// Counts an anonymous step against its address's limit.
pub(crate) fn per_ip(state: &PublicState, ip: ClientIp) -> Result<(), ApiError> {
    let now = time::OffsetDateTime::now_utc().unix_timestamp();
    state.limits.per_ip.check(ip.0, now).map_err(|retry_after| ApiError::Limited {
        retry_after,
        detail: "Too many requests from your address. Wait a minute and try again.".into(),
    })
}

/// Runs password hashing off the async threads.
pub(crate) async fn blocking<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> Result<T, ApiError> {
    tokio::task::spawn_blocking(f).await.map_err(ApiError::internal)
}
