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

/// Runs password hashing off the async threads, a few at a time.
pub(crate) async fn blocking<T: Send + 'static>(
    state: &PublicState,
    f: impl FnOnce() -> T + Send + 'static,
) -> Result<T, ApiError> {
    let _slot = state.limits.hashing.acquire().await.map_err(ApiError::internal)?;
    tokio::task::spawn_blocking(f).await.map_err(ApiError::internal)
}

/// Counts a password check against the email or account it is for.
pub(crate) fn per_password(state: &PublicState, who: String) -> Result<(), ApiError> {
    let now = time::OffsetDateTime::now_utc().unix_timestamp();
    state.limits.per_email.check(who, now).map_err(|retry_after| ApiError::Limited {
        retry_after,
        detail: "Too many tries for this account. Wait a minute, or reset your password.".into(),
    })
}
