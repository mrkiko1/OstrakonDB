//! The account's API keys. A key's secret is shown once, when it is made.

use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use ostrakon_auth::ApiKey;
use ostrakon_domain::account::MAX_KEY_NAME;
use ostrakon_store::{KeyError, KeyRow};
use ostrakon_web::{ApiError, Body, Problem};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::PublicState;
use crate::session::Session;

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct KeyOut {
    pub id: Uuid,
    pub name: String,
    /// The key's last characters, as `ost_live_...4f2a`.
    pub shown: String,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339::option")]
    pub last_used_at: Option<OffsetDateTime>,
    pub can_submit: bool,
}

impl From<KeyRow> for KeyOut {
    fn from(k: KeyRow) -> Self {
        Self {
            shown: format!("{}...{}", ostrakon_auth::KEY_PREFIX, k.hint),
            id: k.id,
            name: k.name,
            created_at: k.created_at,
            last_used_at: k.last_used_at,
            can_submit: k.can_submit,
        }
    }
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct NewKey {
    pub name: String,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct MadeKey {
    /// The whole key. It is never shown again.
    pub key: String,
    pub id: Uuid,
}

#[utoipa::path(get, path = "/site/keys", tag = "keys", responses((status = 200, body = Vec<KeyOut>), (status = "4XX", body = Problem)))]
pub async fn list(State(state): State<PublicState>, Session(s): Session) -> Result<Json<Vec<KeyOut>>, ApiError> {
    Ok(Json(state.store.keys(s.account_id).await?.into_iter().map(KeyOut::from).collect()))
}

#[utoipa::path(post, path = "/site/keys", tag = "keys", request_body = NewKey, responses((status = 200, body = MadeKey), (status = "4XX", body = Problem)))]
pub async fn create(
    State(state): State<PublicState>,
    Session(s): Session,
    Body(b): Body<NewKey>,
) -> Result<Json<MadeKey>, ApiError> {
    let name = b.name.trim();
    if name.is_empty() || name.chars().count() > MAX_KEY_NAME || name.chars().any(char::is_control) {
        return Err(ApiError::BadRequest(format!("Give the key a name of up to {MAX_KEY_NAME} characters.")));
    }
    let key = ApiKey::new().map_err(ApiError::internal)?;
    let id = state.store.create_key(s.account_id, name, &key.hash(), &key.hint()).await.map_err(|e| match e {
        KeyError::Unconfirmed | KeyError::TooMany => ApiError::Conflict(e.to_string()),
        KeyError::Database(e) => e.into(),
    })?;
    Ok(Json(MadeKey { key: key.expose(), id }))
}

/// Stops the key at once.
#[utoipa::path(delete, path = "/site/keys/{id}", tag = "keys", params(("id" = Uuid, Path)), responses((status = 204), (status = "4XX", body = Problem)))]
pub async fn revoke(
    State(state): State<PublicState>,
    Session(s): Session,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    if !state.store.revoke_key(s.account_id, id).await? {
        return Err(ApiError::NotFound("You have no live key with that id."));
    }
    state.limits.keys.invalidate_all();
    Ok(StatusCode::NO_CONTENT)
}
