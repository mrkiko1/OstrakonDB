//! The signed in account: who it is, its plan, and changing or deleting it.

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum_extra::extract::CookieJar;
use ostrakon_auth::{hash_password, verify_password};
use ostrakon_domain::account::check_password;
use ostrakon_domain::{Interval, Limits, Plan, SubscriptionStatus};
use ostrakon_store::DeleteError;
use ostrakon_web::{ApiError, Body, Problem, clear_cookie};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

use super::{blocking, per_password};
use crate::PublicState;
use crate::session::{COOKIE, Session};

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct SubscriptionOut {
    pub status: SubscriptionStatus,
    pub interval: Option<Interval>,
    #[serde(with = "time::serde::rfc3339::option")]
    pub current_period_end: Option<OffsetDateTime>,
    pub cancel_at_period_end: bool,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct Me {
    pub email: String,
    pub confirmed: bool,
    pub plan: Plan,
    pub limits: Limits,
    pub discord_linked: bool,
    #[serde(with = "time::serde::rfc3339")]
    pub password_changed_at: OffsetDateTime,
    pub subscription: Option<SubscriptionOut>,
    /// Whether Partner can be bought yet.
    pub payments: bool,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct PasswordChange {
    pub current: String,
    pub new: String,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct Confirmation {
    pub password: String,
}

#[utoipa::path(get, path = "/site/me", tag = "account", responses((status = 200, body = Me), (status = "4XX", body = Problem)))]
pub async fn me(State(state): State<PublicState>, Session(s): Session) -> Result<Json<Me>, ApiError> {
    let account = state.store.account(s.account_id).await?.ok_or(ApiError::Unauthorized("Sign in first."))?;
    let plan = state.store.plan_of(s.account_id).await?;
    let subscription = state.store.subscription_of(s.account_id).await?.map(|sub| SubscriptionOut {
        status: sub.status,
        interval: sub.interval,
        current_period_end: sub.current_period_end,
        cancel_at_period_end: sub.cancel_at_period_end,
    });
    Ok(Json(Me {
        email: account.email,
        confirmed: account.email_confirmed_at.is_some(),
        plan,
        limits: plan.limits(),
        discord_linked: account.discord_id.is_some(),
        password_changed_at: account.password_changed_at,
        subscription,
        payments: state.polar.is_some(),
    }))
}

/// Keeps this session and ends every other one.
#[utoipa::path(post, path = "/site/password", tag = "account", request_body = PasswordChange, responses((status = 204), (status = "4XX", body = Problem)))]
pub async fn change_password(
    State(state): State<PublicState>,
    Session(s): Session,
    Body(b): Body<PasswordChange>,
) -> Result<StatusCode, ApiError> {
    check_password(&b.new).map_err(|e| ApiError::BadRequest(e.to_string()))?;
    per_password(&state, s.account_id.to_string())?;
    let hash = state.store.password_hash(s.account_id).await?;
    let current = b.current;
    if !blocking(&state, move || verify_password(&current, hash.as_deref())).await? {
        return Err(ApiError::Forbidden("Your current password is not right."));
    }
    let new = b.new;
    let hash = blocking(&state, move || hash_password(&new)).await?.map_err(ApiError::internal)?;
    state.store.set_password(s.account_id, &hash, Some(s.session_id)).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Deletes the account and its keys at once. Asks for the password, since it cannot be undone.
#[utoipa::path(post, path = "/site/account/delete", tag = "account", request_body = Confirmation, responses((status = 204), (status = "4XX", body = Problem)))]
pub async fn delete(
    State(state): State<PublicState>,
    Session(s): Session,
    jar: CookieJar,
    Body(b): Body<Confirmation>,
) -> Result<(CookieJar, StatusCode), ApiError> {
    per_password(&state, s.account_id.to_string())?;
    let hash = state.store.password_hash(s.account_id).await?;
    let password = b.password;
    if !blocking(&state, move || verify_password(&password, hash.as_deref())).await? {
        return Err(ApiError::Forbidden("That password is not right."));
    }
    state.store.delete_account(s.account_id).await.map_err(|e| match e {
        DeleteError::Subscribed => ApiError::Conflict(e.to_string()),
        DeleteError::Database(e) => e.into(),
    })?;
    state.limits.keys.invalidate_all();
    Ok((jar.add(clear_cookie(COOKIE)), StatusCode::NO_CONTENT))
}
