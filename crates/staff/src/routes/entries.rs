//! Finding any entry, revoking a published one, and granting Partner by hand.

use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use ostrakon_domain::{Category, Email, EntryKind, Sha256, Status, defang};
use ostrakon_web::{ApiError, Body, Problem};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::StaffState;
use crate::session::{Admin, Staff};

#[derive(Debug, Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
pub struct Find {
    /// The start of a domain or link, or a whole SHA-256.
    pub q: String,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct EntryItem {
    pub id: Uuid,
    #[serde(rename = "type")]
    pub kind: EntryKind,
    pub title: String,
    pub category: Category,
    pub status: Status,
    #[serde(with = "time::serde::rfc3339")]
    pub last_seen: OffsetDateTime,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct Reason {
    pub reason: String,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct Grant {
    pub email: String,
    pub granted: bool,
    pub reason: String,
}

fn reason(text: &str) -> Result<&str, ApiError> {
    let text = text.trim();
    if text.is_empty() || text.chars().count() > 500 || text.chars().any(char::is_control) {
        return Err(ApiError::BadRequest("Give a reason of up to 500 characters for the audit log.".into()));
    }
    Ok(text)
}

#[utoipa::path(get, path = "/staff/entries", tag = "entries", params(Find), responses((status = 200, body = Vec<EntryItem>), (status = "4XX", body = Problem)))]
pub async fn find(
    State(state): State<StaffState>,
    _: Staff,
    Query(f): Query<Find>,
) -> Result<Json<Vec<EntryItem>>, ApiError> {
    let q = f.q.trim().to_ascii_lowercase();
    if q.len() < 3 || q.len() > 2048 {
        return Err(ApiError::BadRequest("Type at least three characters.".into()));
    }
    let sha = q.parse::<Sha256>().ok();
    let found = state.store.search_entries(&q, sha.as_ref().map(|s| &s.0[..])).await?;
    Ok(Json(
        found
            .iter()
            .map(|e| EntryItem {
                id: e.id,
                kind: e.kind,
                title: e.value.as_deref().map(defang).or_else(|| e.sha256.map(|s| s.to_string())).unwrap_or_default(),
                category: e.category,
                status: e.status,
                last_seen: e.last_seen,
            })
            .collect(),
    ))
}

#[utoipa::path(post, path = "/staff/entries/{id}/revoke", tag = "entries", params(("id" = Uuid, Path)), request_body = Reason,
    responses((status = 204), (status = "4XX", body = Problem)))]
pub async fn revoke(
    State(state): State<StaffState>,
    Admin(s): Admin,
    Path(id): Path<Uuid>,
    Body(b): Body<Reason>,
) -> Result<StatusCode, ApiError> {
    if !state.store.revoke(id, s.account_id, reason(&b.reason)?).await? {
        return Err(ApiError::Conflict("Only a published entry can be revoked.".into()));
    }
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(post, path = "/staff/partner", tag = "entries", request_body = Grant, responses((status = 204), (status = "4XX", body = Problem)))]
pub async fn partner(
    State(state): State<StaffState>,
    Admin(s): Admin,
    Body(b): Body<Grant>,
) -> Result<StatusCode, ApiError> {
    let email = Email::parse(&b.email).map_err(|e| ApiError::BadRequest(e.to_string()))?;
    let account = state.store.credentials(&email).await?.ok_or(ApiError::NotFound("No account has that address."))?;
    state.store.set_partner_grant(account.id, b.granted, s.account_id, reason(&b.reason)?).await?;
    Ok(StatusCode::NO_CONTENT)
}
