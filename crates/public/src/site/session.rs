//! Signing up, signing in and out, and the mailed links that confirm an address or reset a password.

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum_extra::extract::CookieJar;
use ostrakon_auth::{Secret, hash_password, verify_password};
use ostrakon_domain::Email;
use ostrakon_domain::account::{EmailPurpose, SessionScope, check_password};
use ostrakon_mail::Mail;
use ostrakon_web::{ApiError, Body, ClientIp, Problem, SameSite, clear_cookie, session_cookie};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{blocking, per_ip, per_password};
use crate::PublicState;
use crate::session::{COOKIE, Session};

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct EmailOnly {
    pub email: String,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct Known {
    /// Whether the address has an account: the page then asks for its password, or for a new one.
    pub known: bool,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct EmailPassword {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct TokenOnly {
    pub token: String,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct NewPassword {
    pub token: String,
    pub password: String,
}

fn email(input: &str) -> Result<Email, ApiError> {
    Email::parse(input).map_err(|_| ApiError::BadRequest("Enter a full email address, like name@example.com.".into()))
}

/// Says whether an address is new or known. Anyone can learn this, so it is limited per address.
#[utoipa::path(post, path = "/site/email", tag = "session", request_body = EmailOnly, responses((status = 200, body = Known), (status = "4XX", body = Problem)))]
pub async fn known(
    State(state): State<PublicState>,
    ip: ClientIp,
    Body(b): Body<EmailOnly>,
) -> Result<Json<Known>, ApiError> {
    per_ip(&state, ip)?;
    Ok(Json(Known { known: state.store.email_known(&email(&b.email)?).await? }))
}

#[utoipa::path(post, path = "/site/register", tag = "session", request_body = EmailPassword, responses((status = 204), (status = "4XX", body = Problem)))]
pub async fn register(
    State(state): State<PublicState>,
    ip: ClientIp,
    jar: CookieJar,
    Body(b): Body<EmailPassword>,
) -> Result<(CookieJar, StatusCode), ApiError> {
    per_ip(&state, ip)?;
    let address = email(&b.email)?;
    check_password(&b.password).map_err(|e| ApiError::BadRequest(e.to_string()))?;
    let password = b.password;
    let hash = blocking(&state, move || hash_password(&password)).await?.map_err(ApiError::internal)?;
    let account = state
        .store
        .create_account(&address, &hash)
        .await?
        .ok_or_else(|| ApiError::Conflict("That address already has an account. Sign in instead.".into()))?;
    send_link(&state, account, address.as_str(), EmailPurpose::Confirm).await;
    Ok((start_session(&state, jar, account).await?, StatusCode::NO_CONTENT))
}

/// The same answer for an unknown address and a wrong password, after the same work.
#[utoipa::path(post, path = "/site/login", tag = "session", request_body = EmailPassword, responses((status = 204), (status = "4XX", body = Problem)))]
pub async fn login(
    State(state): State<PublicState>,
    ip: ClientIp,
    jar: CookieJar,
    Body(b): Body<EmailPassword>,
) -> Result<(CookieJar, StatusCode), ApiError> {
    per_ip(&state, ip)?;
    let address = email(&b.email)?;
    per_password(&state, address.as_str().to_owned())?;
    let credentials = state.store.credentials(&address).await?;
    let (password, hash) = (b.password, credentials.as_ref().map(|c| c.password_hash.clone()));
    let ok = blocking(&state, move || verify_password(&password, hash.as_deref())).await?;
    match credentials {
        Some(c) if ok => Ok((start_session(&state, jar, c.id).await?, StatusCode::NO_CONTENT)),
        _ => Err(ApiError::Unauthorized("That email and password don't match.")),
    }
}

#[utoipa::path(post, path = "/site/logout", tag = "session", responses((status = 204)))]
pub async fn logout(
    State(state): State<PublicState>,
    session: Option<Session>,
    jar: CookieJar,
) -> Result<(CookieJar, StatusCode), ApiError> {
    if let Some(Session(s)) = session {
        state.store.end_session(s.session_id).await?;
    }
    Ok((jar.add(clear_cookie(COOKIE)), StatusCode::NO_CONTENT))
}

#[utoipa::path(post, path = "/site/email/confirm", tag = "session", request_body = TokenOnly, responses((status = 204), (status = "4XX", body = Problem)))]
pub async fn confirm(
    State(state): State<PublicState>,
    ip: ClientIp,
    Body(b): Body<TokenOnly>,
) -> Result<StatusCode, ApiError> {
    per_ip(&state, ip)?;
    let account = state
        .store
        .consume_email_token(&Secret::hash_of(&b.token), EmailPurpose::Confirm)
        .await?
        .ok_or(ApiError::Gone("This link was used or has expired. Send a new one from the dashboard."))?;
    state.store.confirm_email(account).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(post, path = "/site/email/resend", tag = "session", responses((status = 204), (status = "4XX", body = Problem)))]
pub async fn resend(
    State(state): State<PublicState>,
    ip: ClientIp,
    Session(s): Session,
) -> Result<StatusCode, ApiError> {
    per_ip(&state, ip)?;
    send_link(&state, s.account_id, &s.email, EmailPurpose::Confirm).await;
    Ok(StatusCode::NO_CONTENT)
}

/// Always answers the same, so it cannot be used to learn which addresses have accounts.
#[utoipa::path(post, path = "/site/password/forgot", tag = "session", request_body = EmailOnly, responses((status = 204), (status = "4XX", body = Problem)))]
pub async fn forgot(
    State(state): State<PublicState>,
    ip: ClientIp,
    Body(b): Body<EmailOnly>,
) -> Result<StatusCode, ApiError> {
    per_ip(&state, ip)?;
    let address = email(&b.email)?;
    if let Some(c) = state.store.credentials(&address).await? {
        send_link(&state, c.id, address.as_str(), EmailPurpose::Reset).await;
    }
    Ok(StatusCode::NO_CONTENT)
}

/// Sets the new password and signs the account out everywhere.
#[utoipa::path(post, path = "/site/password/reset", tag = "session", request_body = NewPassword, responses((status = 204), (status = "4XX", body = Problem)))]
pub async fn reset(
    State(state): State<PublicState>,
    ip: ClientIp,
    Body(b): Body<NewPassword>,
) -> Result<StatusCode, ApiError> {
    per_ip(&state, ip)?;
    check_password(&b.password).map_err(|e| ApiError::BadRequest(e.to_string()))?;
    let account = state
        .store
        .consume_email_token(&Secret::hash_of(&b.token), EmailPurpose::Reset)
        .await?
        .ok_or(ApiError::Gone("This link was used or has expired. Ask for a new one."))?;
    let password = b.password;
    let hash = blocking(&state, move || hash_password(&password)).await?.map_err(ApiError::internal)?;
    state.store.set_password(account, &hash, None).await?;
    // whoever reset it read the mail, so the address is confirmed too
    state.store.confirm_email(account).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub(crate) async fn start_session(state: &PublicState, jar: CookieJar, account: Uuid) -> Result<CookieJar, ApiError> {
    let secret = Secret::new().map_err(ApiError::internal)?;
    state.store.create_session(account, SessionScope::Site, &secret.hash()).await?;
    Ok(jar.add(session_cookie(COOKIE, secret.expose().to_owned(), SessionScope::Site.idle(), SameSite::Lax)))
}

/// Mails a confirmation or reset link. A failure is logged and the account holder can ask again;
/// the request itself still succeeds, so nobody learns more from a failure than from a success.
async fn send_link(state: &PublicState, account: Uuid, to: &str, purpose: EmailPurpose) {
    let now = time::OffsetDateTime::now_utc().unix_timestamp();
    if state.limits.mail.check(format!("{account}-{purpose}"), now).is_err() {
        tracing::warn!(?purpose, "link mail skipped: too many for one account");
        return;
    }
    let sent = async {
        let secret = Secret::new().map_err(ApiError::internal)?;
        state.store.create_email_token(account, purpose, &secret.hash()).await?;
        let (path, mail) = match purpose {
            EmailPurpose::Confirm => ("confirm", Mail::confirm as fn(&str, &str) -> Mail),
            EmailPurpose::Reset => ("reset", Mail::reset as fn(&str, &str) -> Mail),
        };
        let link = format!("{}/{path}#{}", state.config.site_origin, secret.expose());
        let idempotency = format!("{path}-{}", data_encoding::HEXLOWER.encode(&secret.hash()[..8]));
        state.mailer.send(&mail(to, &link), &idempotency).await.map_err(ApiError::internal)
    };
    if let Err(e) = sent.await {
        tracing::error!(error = %e, ?purpose, "link mail failed");
    }
}
