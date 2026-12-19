//! Open appeals, oldest first. The target answer time is seven days.

use axum::Json;
use axum::extract::{Path, State};
use axum::response::Response;
use ostrakon_domain::{AppealProof, EntryKind, defang};
use ostrakon_store::{AppealError, AppealView};
use ostrakon_web::{ApiError, Body, Problem};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::StaffState;
use crate::session::Staff;

/// Longest reply staff can write; the appellant reads it through their link.
const MAX_REPLY: usize = 2000;

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct AppealItem {
    pub id: Uuid,
    pub entry_id: Uuid,
    #[serde(rename = "type")]
    pub kind: EntryKind,
    pub title: String,
    pub reason: String,
    pub proof: AppealProof,
    /// Whether the owner placed the DNS record, for domain and link appeals.
    pub dns_verified: bool,
    pub has_image: bool,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
}

impl From<AppealView> for AppealItem {
    fn from(a: AppealView) -> Self {
        let title = a
            .value
            .as_deref()
            .map(defang)
            .or_else(|| a.sha256.as_deref().map(|s| data_encoding::HEXLOWER.encode(s)))
            .unwrap_or_default();
        Self {
            id: a.id,
            entry_id: a.entry_id,
            kind: a.kind,
            title,
            reason: a.reason,
            proof: a.proof,
            dns_verified: a.dns_verified,
            has_image: a.has_image,
            created_at: a.created_at,
        }
    }
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct AppealDecision {
    /// True when the entry was wrong: it is revoked and a removal goes out.
    pub uphold: bool,
    pub reply: String,
}

#[utoipa::path(get, path = "/staff/appeals", tag = "appeals", responses((status = 200, body = Vec<AppealItem>), (status = "4XX", body = Problem)))]
pub async fn list(State(state): State<StaffState>, _: Staff) -> Result<Json<Vec<AppealItem>>, ApiError> {
    Ok(Json(state.store.open_appeals().await?.into_iter().map(AppealItem::from).collect()))
}

#[utoipa::path(get, path = "/staff/appeals/{id}/image", tag = "appeals", params(("id" = Uuid, Path)), responses((status = 200, content_type = "image/jpeg"), (status = "4XX", body = Problem)))]
pub async fn image(
    State(state): State<StaffState>,
    Staff(s): Staff,
    Path(id): Path<Uuid>,
) -> Result<Response, ApiError> {
    let file = state.store.appeal_image(id).await?;
    state
        .store
        .audit(Some(s.account_id), "evidence.view", Some(&id.to_string()), serde_json::json!({ "appeal": true }))
        .await?;
    super::image(&state, file).await
}

#[utoipa::path(post, path = "/staff/appeals/{id}/decide", tag = "appeals", params(("id" = Uuid, Path)), request_body = AppealDecision,
    responses((status = 204), (status = "4XX", body = Problem)))]
pub async fn decide(
    State(state): State<StaffState>,
    Staff(s): Staff,
    Path(id): Path<Uuid>,
    Body(d): Body<AppealDecision>,
) -> Result<axum::http::StatusCode, ApiError> {
    let reply = d.reply.trim();
    if reply.is_empty() || reply.chars().count() > MAX_REPLY || reply.chars().any(|c| c.is_control() && c != '\n') {
        return Err(ApiError::BadRequest(format!("Write the appellant a reply of up to {MAX_REPLY} characters.")));
    }
    let file = state.store.decide_appeal(id, s.account_id, d.uphold, reply).await.map_err(|e| match e {
        AppealError::Database(e) => e.into(),
        other => ApiError::Conflict(other.to_string()),
    })?;
    if let Some(file) = file
        && let Err(e) = state.evidence.delete(&file).await
    {
        tracing::error!(error = %e, "appeal image not deleted");
    }
    Ok(axum::http::StatusCode::NO_CONTENT)
}
