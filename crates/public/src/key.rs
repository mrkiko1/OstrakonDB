//! Requests to `/v1` carry an API key. Its account's plan decides the limits.

use axum::extract::FromRequestParts;
use axum::http::header::AUTHORIZATION;
use axum::http::request::Parts;
use axum::http::{HeaderName, HeaderValue};
use axum::response::{IntoResponse, Response};
use ostrakon_auth::ApiKey;
use ostrakon_limiter::{Verdict, Which};
use ostrakon_store::KeyAuth;
use ostrakon_web::ApiError;
use time::OffsetDateTime;

use crate::PublicState;

/// The header with what is left of the month after a request.
pub const REMAINING: HeaderName = HeaderName::from_static("ostrakon-remaining-month");

/// The key a request was made with.
#[derive(Debug, Clone, Copy)]
pub struct Key(pub KeyAuth, pub [u8; 32]);

impl FromRequestParts<PublicState> for Key {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &PublicState) -> Result<Self, ApiError> {
        let missing = "Send your API key as Authorization: Bearer ost_live_...";
        let header =
            parts.headers.get(AUTHORIZATION).and_then(|v| v.to_str().ok()).ok_or(ApiError::Unauthorized(missing))?;
        let presented = header.strip_prefix("Bearer ").ok_or(ApiError::Unauthorized(missing))?;
        let hash = ApiKey::presented_hash(presented.trim())
            .ok_or(ApiError::Unauthorized("That is not an OstrakonDB API key."))?;
        let key = if let Some(known) = state.limits.keys.get(&hash) {
            known
        } else {
            let key = state.store.authenticate_key(&hash).await?.ok_or(ApiError::Unauthorized(
                "That key does not exist or was revoked. Make a new one in the dashboard.",
            ))?;
            state.limits.keys.insert(hash, key);
            key
        };
        if state.limits.touched.get(&key.key_id).is_none() {
            state.limits.touched.insert(key.key_id, ());
            state.store.touch_key(key.key_id).await?;
        }
        Ok(Self(key, hash))
    }
}

/// A response with the month's remaining allowance in its headers.
#[derive(Debug)]
pub struct Counted<T>(pub u64, pub T);

impl<T: IntoResponse> IntoResponse for Counted<T> {
    fn into_response(self) -> Response {
        let mut response = self.1.into_response();
        response.headers_mut().insert(REMAINING, HeaderValue::from(self.0));
        response
    }
}

impl Key {
    /// Counts a request of `items` lookups against the account's limits. Returns what is left of
    /// the month.
    pub async fn charge(&self, state: &PublicState, items: u32) -> Result<u64, ApiError> {
        let limits = self.0.plan.limits();
        for _ in 0..2 {
            let now = OffsetDateTime::now_utc();
            match state.limits.accounts.check(self.0.account_id, &limits, items, now) {
                Verdict::Allowed { remaining_month } => return Ok(remaining_month),
                Verdict::Limited(l) => {
                    let detail = match l.which {
                        Which::Second => {
                            format!("Your plan allows {} requests a second. Slow down and retry.", l.limit)
                        }
                        Which::Minute => {
                            format!("Your plan allows {} requests a minute. Retry when the minute is over.", l.limit)
                        }
                        Which::Month => format!(
                            "Your plan allows {} lookups a month and this would pass it. Partner raises the limit.",
                            l.limit
                        ),
                    };
                    return Err(ApiError::Limited { retry_after: l.retry_after, detail });
                }
                Verdict::NeedsBaseline => {
                    let used = state.store.month_usage(self.0.account_id).await?;
                    state.limits.accounts.seed(self.0.account_id, now, used.unsigned_abs());
                }
            }
        }
        Err(ApiError::internal("the monthly count did not load"))
    }

    /// Writing asks the database, not the cache: a key just revoked or unapproved sends nothing.
    pub async fn require_submitter(&self, state: &PublicState) -> Result<(), ApiError> {
        if state.store.authenticate_key(&self.1).await?.is_some_and(|key| key.can_submit) {
            Ok(())
        } else {
            Err(ApiError::Forbidden(
                "This key is not approved to submit. Ask us to approve the app or bot that uses it.",
            ))
        }
    }
}
