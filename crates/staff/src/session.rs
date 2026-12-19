//! Staff sessions. A session starts with the password and works only once the second factor is in;
//! admin routes also check the role. All of it is decided here, on the server.

use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use ostrakon_auth::Secret;
use ostrakon_domain::StaffRole;
use ostrakon_domain::account::SessionScope;
use ostrakon_store::SessionAccount;
use ostrakon_web::{ApiError, session_secret};

use crate::StaffState;

pub const COOKIE: &str = "__Host-ostrakon-staff";

/// A staff member who entered their password but maybe not yet their code.
#[derive(Debug, Clone)]
pub struct Started(pub SessionAccount, pub StaffRole);

/// A staff member past the second factor.
#[derive(Debug, Clone)]
pub struct Staff(pub SessionAccount);

/// An admin past the second factor.
#[derive(Debug, Clone)]
pub struct Admin(pub SessionAccount);

impl FromRequestParts<StaffState> for Started {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &StaffState) -> Result<Self, ApiError> {
        let secret = session_secret(&parts.headers, COOKIE).ok_or(ApiError::Unauthorized("Sign in first."))?;
        let session = state.store.session(&Secret::hash_of(&secret), SessionScope::Staff).await?;
        let session = session.ok_or(ApiError::Unauthorized("Your session ended. Sign in again."))?;
        let role = session.role.ok_or(ApiError::Forbidden("This account is not staff."))?;
        Ok(Self(session, role))
    }
}

impl FromRequestParts<StaffState> for Staff {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &StaffState) -> Result<Self, ApiError> {
        let Started(session, _) = Started::from_request_parts(parts, state).await?;
        if !session.second_factor {
            return Err(ApiError::Unauthorized("Enter the code from your authenticator app first."));
        }
        Ok(Self(session))
    }
}

impl FromRequestParts<StaffState> for Admin {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &StaffState) -> Result<Self, ApiError> {
        let Staff(session) = Staff::from_request_parts(parts, state).await?;
        if session.role != Some(StaffRole::Admin) {
            return Err(ApiError::Forbidden("Only an admin can do this."));
        }
        Ok(Self(session))
    }
}
