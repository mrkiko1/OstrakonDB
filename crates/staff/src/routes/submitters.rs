//! Keys and whether each may submit. Buying Partner never grants this: an admin approves each app or bot.

use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use ostrakon_web::{ApiError, Body, Problem};
use serde::{Deserialize, Serialize};
use serde_json::json;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::StaffState;
use crate::session::{Admin, Staff};

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct SubmitterOut {
    pub key_id: Uuid,
    pub name: String,
    pub email: String,
    pub can_submit: bool,
    pub submissions: i64,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct Approval {
    pub approved: bool,
}

#[utoipa::path(get, path = "/staff/submitters", tag = "submitters", responses((status = 200, body = Vec<SubmitterOut>), (status = "4XX", body = Problem)))]
pub async fn list(State(state): State<StaffState>, _: Staff) -> Result<Json<Vec<SubmitterOut>>, ApiError> {
    let keys = state.store.submitters().await?;
    Ok(Json(
        keys.into_iter()
            .map(|k| SubmitterOut {
                key_id: k.key_id,
                name: k.name,
                email: k.email,
                can_submit: k.can_submit,
                submissions: k.submissions,
                created_at: k.created_at,
            })
            .collect(),
    ))
}

#[utoipa::path(post, path = "/staff/submitters/{key}", tag = "submitters", params(("key" = Uuid, Path)), request_body = Approval,
    responses((status = 204), (status = "4XX", body = Problem)))]
pub async fn approve(
    State(state): State<StaffState>,
    Admin(s): Admin,
    Path(key): Path<Uuid>,
    Body(b): Body<Approval>,
) -> Result<StatusCode, ApiError> {
    if !state.store.set_submit_approval(key, b.approved, s.account_id).await? {
        return Err(ApiError::NotFound("No live key has that id."));
    }
    let action = if b.approved { "key.approve" } else { "key.unapprove" };
    state.store.audit(Some(s.account_id), action, Some(&key.to_string()), json!({})).await?;
    Ok(StatusCode::NO_CONTENT)
}
