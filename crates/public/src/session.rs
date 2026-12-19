//! The site's pages use a session cookie instead of a key.

use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use ostrakon_domain::account::SessionScope;
use ostrakon_store::SessionAccount;
use ostrakon_web::{ApiError, session_secret};

use crate::PublicState;

pub const COOKIE: &str = "__Host-ostrakon";

/// The signed in account.
#[derive(Debug, Clone)]
pub struct Session(pub SessionAccount);

impl FromRequestParts<PublicState> for Session {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &PublicState) -> Result<Self, ApiError> {
        let secret = session_secret(&parts.headers, COOKIE).ok_or(ApiError::Unauthorized("Sign in first."))?;
        let hash = ostrakon_auth::Secret::hash_of(&secret);
        state
            .store
            .session(&hash, SessionScope::Site)
            .await?
            .map(Self)
            .ok_or(ApiError::Unauthorized("Your session ended. Sign in again."))
    }
}

impl axum::extract::OptionalFromRequestParts<PublicState> for Session {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &PublicState) -> Result<Option<Self>, ApiError> {
        match <Self as FromRequestParts<PublicState>>::from_request_parts(parts, state).await {
            Ok(session) => Ok(Some(session)),
            Err(ApiError::Unauthorized(_)) => Ok(None),
            Err(e) => Err(e),
        }
    }
}
