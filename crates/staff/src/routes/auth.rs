//! Staff sign in: password, then a TOTP code. A first sign in sets up the authenticator app.

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum_extra::extract::CookieJar;
use ostrakon_auth::{Secret, Totp, verify_password};
use ostrakon_domain::account::SessionScope;
use ostrakon_domain::{Email, StaffRole};
use ostrakon_vault::Purpose;
use ostrakon_web::{ApiError, Body, ClientIp, Problem, SameSite, clear_cookie, session_cookie};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

use crate::StaffState;
use crate::session::{COOKIE, Started};

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct Login {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct Code {
    pub code: String,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct Me {
    pub email: String,
    pub role: StaffRole,
    /// Whether the code was entered for this session.
    pub second_factor: bool,
    /// Whether an authenticator app is set up yet.
    pub totp_ready: bool,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct TotpSetup {
    /// For the authenticator app to scan as a QR code, or to type in.
    pub uri: String,
    pub secret: String,
}

fn limited(state: &StaffState, ip: ClientIp, account: &str) -> Result<(), ApiError> {
    let now = OffsetDateTime::now_utc().unix_timestamp();
    let wait = |retry_after| ApiError::Limited { retry_after, detail: "Too many tries. Wait a minute.".into() };
    state.per_ip.check(ip.0, now).map_err(wait)?;
    state.per_account.check(account.to_owned(), now).map_err(wait)
}

#[utoipa::path(post, path = "/staff/login", tag = "auth", request_body = Login, responses((status = 204), (status = "4XX", body = Problem)))]
pub async fn login(
    State(state): State<StaffState>,
    ip: ClientIp,
    jar: CookieJar,
    Body(b): Body<Login>,
) -> Result<(CookieJar, StatusCode), ApiError> {
    let wrong = ApiError::Unauthorized("That email and password don't match a staff account.");
    let Ok(email) = Email::parse(&b.email) else { return Err(wrong) };
    limited(&state, ip, email.as_str())?;
    let credentials = state.store.credentials(&email).await?;
    let (password, hash) = (b.password, credentials.as_ref().map(|c| c.password_hash.clone()));
    let ok = tokio::task::spawn_blocking(move || verify_password(&password, hash.as_deref()))
        .await
        .map_err(ApiError::internal)?;
    let Some(account) = credentials.filter(|_| ok) else { return Err(wrong) };
    if state.store.staff_role(account.id).await?.is_none() {
        return Err(wrong);
    }
    let secret = Secret::new().map_err(ApiError::internal)?;
    state.store.create_session(account.id, SessionScope::Staff, &secret.hash()).await?;
    let cookie = session_cookie(COOKIE, secret.expose().to_owned(), SessionScope::Staff.idle(), SameSite::Strict);
    Ok((jar.add(cookie), StatusCode::NO_CONTENT))
}

#[utoipa::path(get, path = "/staff/me", tag = "auth", responses((status = 200, body = Me), (status = "4XX", body = Problem)))]
pub async fn me(State(state): State<StaffState>, Started(s, role): Started) -> Result<Json<Me>, ApiError> {
    let totp_ready = state.store.totp_secret(s.account_id).await?.is_some_and(|(_, confirmed)| confirmed);
    Ok(Json(Me { email: s.email, role, second_factor: s.second_factor, totp_ready }))
}

/// Makes a new secret while none is confirmed. Once a code was accepted, the secret never shows again.
#[utoipa::path(post, path = "/staff/totp/setup", tag = "auth", responses((status = 200, body = TotpSetup), (status = "4XX", body = Problem)))]
pub async fn setup(State(state): State<StaffState>, Started(s, _): Started) -> Result<Json<TotpSetup>, ApiError> {
    let totp = Totp::generate().map_err(ApiError::internal)?;
    let sealed = state.vault.seal(Purpose::Totp, totp.bytes()).map_err(ApiError::internal)?;
    if !state.store.put_totp_secret(s.account_id, &sealed).await? {
        return Err(ApiError::Conflict(
            "Your authenticator app is already set up. If you lost it, ask whoever runs the server to reset it.".into(),
        ));
    }
    Ok(Json(TotpSetup { uri: totp.uri(&s.email), secret: data_encoding::BASE32_NOPAD.encode(totp.bytes()) }))
}

/// Checks a code. Each code works once; the first accepted one also confirms the setup.
#[utoipa::path(post, path = "/staff/totp", tag = "auth", request_body = Code, responses((status = 204), (status = "4XX", body = Problem)))]
pub async fn verify(
    State(state): State<StaffState>,
    ip: ClientIp,
    Started(s, _): Started,
    Body(b): Body<Code>,
) -> Result<StatusCode, ApiError> {
    limited(&state, ip, &s.account_id.to_string())?;
    let (sealed, _) = state
        .store
        .totp_secret(s.account_id)
        .await?
        .ok_or(ApiError::Conflict("Set up your authenticator app first.".into()))?;
    let totp = Totp::from_bytes(state.vault.open(Purpose::Totp, &sealed).map_err(ApiError::internal)?);
    let now = OffsetDateTime::now_utc().unix_timestamp().unsigned_abs();
    let step = totp
        .check(b.code.trim(), now)
        .ok_or(ApiError::Unauthorized("That code is not right. Codes change every 30 seconds."))?;
    if !state.store.accept_totp_step(s.account_id, step).await? {
        return Err(ApiError::Unauthorized("That code was already used. Wait for the next one."));
    }
    state.store.mark_second_factor(s.session_id).await?;
    state.store.audit(Some(s.account_id), "staff.sign_in", None, serde_json::json!({})).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(post, path = "/staff/logout", tag = "auth", responses((status = 204)))]
pub async fn logout(
    State(state): State<StaffState>,
    session: Result<Started, ApiError>,
    jar: CookieJar,
) -> Result<(CookieJar, StatusCode), ApiError> {
    if let Ok(Started(s, _)) = session {
        state.store.end_session(s.session_id).await?;
    }
    Ok((jar.add(clear_cookie(COOKIE)), StatusCode::NO_CONTENT))
}
