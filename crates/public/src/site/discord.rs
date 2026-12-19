//! Linking a Discord account in settings. Nothing requires it; it only records which Discord account
//! the person owns.

use std::time::Duration;

use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::Redirect;
use ostrakon_auth::Secret;
use ostrakon_web::{ApiError, Problem};
use serde::Deserialize;

use crate::PublicState;
use crate::session::Session;

const AUTHORIZE: &str = "https://discord.com/oauth2/authorize";
const TOKEN: &str = "https://discord.com/api/oauth2/token";
const ME: &str = "https://discord.com/api/users/@me";

#[derive(Debug, Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
pub struct Callback {
    pub code: Option<String>,
    pub state: Option<String>,
}

#[derive(Deserialize)]
struct Token {
    access_token: String,
}

#[derive(Deserialize)]
struct User {
    id: String,
}

fn redirect_uri(state: &PublicState) -> String {
    format!("{}/site/discord/callback", state.config.site_origin)
}

fn settings(outcome: &str) -> Redirect {
    Redirect::to(&format!("/dashboard/settings?discord={outcome}"))
}

/// Sends the browser to Discord, with a one-time state tied to this account.
#[utoipa::path(get, path = "/site/discord/start", tag = "account", responses((status = 303), (status = "4XX", body = Problem)))]
pub async fn start(State(state): State<PublicState>, Session(s): Session) -> Result<Redirect, ApiError> {
    let discord = state.discord.as_ref().ok_or(ApiError::Unavailable("Discord linking is not set up yet."))?;
    let secret = Secret::new().map_err(ApiError::internal)?;
    state.store.create_oauth_state(s.account_id, &secret.hash()).await?;
    let query = [
        ("response_type", "code"),
        ("client_id", discord.client_id.as_str()),
        ("scope", "identify"),
        ("state", secret.expose()),
        ("redirect_uri", &redirect_uri(&state)),
        ("prompt", "none"),
    ];
    let url = reqwest::Url::parse_with_params(AUTHORIZE, query).map_err(ApiError::internal)?;
    Ok(Redirect::to(url.as_str()))
}

/// Discord sends the browser back here. Whatever happens, it lands on settings with the outcome.
#[utoipa::path(get, path = "/site/discord/callback", tag = "account", params(Callback), responses((status = 303)))]
pub async fn callback(
    State(state): State<PublicState>,
    session: Option<Session>,
    Query(q): Query<Callback>,
) -> Redirect {
    let linked = async {
        let Session(s) = session?;
        let discord = state.discord.as_ref()?;
        let (code, oauth_state) = (q.code?, q.state?);
        if !state.store.consume_oauth_state(&Secret::hash_of(&oauth_state), s.account_id).await.ok()? {
            return None;
        }
        let http = reqwest::Client::builder().timeout(Duration::from_secs(10)).build().ok()?;
        let form = [
            ("grant_type", "authorization_code"),
            ("code", code.as_str()),
            ("redirect_uri", &redirect_uri(&state)),
            ("client_id", discord.client_id.as_str()),
            ("client_secret", discord.client_secret.as_str()),
        ];
        let token: Token =
            http.post(TOKEN).form(&form).send().await.ok()?.error_for_status().ok()?.json().await.ok()?;
        let user: User = http
            .get(ME)
            .bearer_auth(token.access_token)
            .send()
            .await
            .ok()?
            .error_for_status()
            .ok()?
            .json()
            .await
            .ok()?;
        state.store.link_discord(s.account_id, user.id.parse().ok()?).await.ok()
    };
    match linked.await {
        Some(true) => settings("linked"),
        Some(false) => settings("taken"),
        None => settings("failed"),
    }
}

#[utoipa::path(delete, path = "/site/discord", tag = "account", responses((status = 204), (status = "4XX", body = Problem)))]
pub async fn unlink(State(state): State<PublicState>, Session(s): Session) -> Result<StatusCode, ApiError> {
    state.store.unlink_discord(s.account_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
