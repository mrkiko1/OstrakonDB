//! The never-list and the shared hosts.

use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use ostrakon_domain::Domain;
use ostrakon_store::HostList;
use ostrakon_web::{ApiError, Body, Problem};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

use crate::StaffState;
use crate::session::{Admin, Staff};

#[derive(Debug, Clone, Copy, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum List {
    Never,
    Shared,
}

impl From<List> for HostList {
    fn from(l: List) -> Self {
        match l {
            List::Never => Self::Never,
            List::Shared => Self::Shared,
        }
    }
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct HostOut {
    pub host: String,
    pub reason: String,
    #[serde(with = "time::serde::rfc3339")]
    pub added_at: OffsetDateTime,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct NewHost {
    pub host: String,
    pub reason: String,
}

#[utoipa::path(get, path = "/staff/hosts/{list}", tag = "hosts", params(("list" = List, Path)), responses((status = 200, body = Vec<HostOut>), (status = "4XX", body = Problem)))]
pub async fn list(
    State(state): State<StaffState>,
    _: Staff,
    Path(list): Path<List>,
) -> Result<Json<Vec<HostOut>>, ApiError> {
    let hosts = state.store.hosts(list.into()).await?;
    Ok(Json(hosts.into_iter().map(|h| HostOut { host: h.host, reason: h.reason, added_at: h.added_at }).collect()))
}

#[utoipa::path(post, path = "/staff/hosts/{list}", tag = "hosts", params(("list" = List, Path)), request_body = NewHost,
    responses((status = 204), (status = "4XX", body = Problem)))]
pub async fn add(
    State(state): State<StaffState>,
    Admin(s): Admin,
    Path(list): Path<List>,
    Body(b): Body<NewHost>,
) -> Result<StatusCode, ApiError> {
    let host = Domain::parse(&b.host).map_err(|e| ApiError::BadRequest(e.to_string()))?;
    let reason = b.reason.trim();
    if reason.is_empty() || reason.chars().count() > 200 || reason.chars().any(char::is_control) {
        return Err(ApiError::BadRequest("Give a reason of up to 200 characters.".into()));
    }
    state.store.add_host(list.into(), &host, reason, s.account_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(delete, path = "/staff/hosts/{list}/{host}", tag = "hosts", params(("list" = List, Path), ("host" = String, Path)),
    responses((status = 204), (status = "4XX", body = Problem)))]
pub async fn remove(
    State(state): State<StaffState>,
    Admin(s): Admin,
    Path((list, host)): Path<(List, String)>,
) -> Result<StatusCode, ApiError> {
    if !state.store.remove_host(list.into(), &host, s.account_id).await? {
        return Err(ApiError::NotFound("That host is not on the list."));
    }
    Ok(StatusCode::NO_CONTENT)
}
