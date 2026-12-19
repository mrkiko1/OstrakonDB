use axum::Json;
use axum::extract::{Query, State};
use ostrakon_web::{ApiError, Problem};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

use crate::StaffState;
use crate::session::Staff;

#[derive(Debug, Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
pub struct Page {
    /// The id of the last line already shown; leave out for the newest.
    pub before: Option<i64>,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct AuditOut {
    pub id: i64,
    #[serde(with = "time::serde::rfc3339")]
    pub at: OffsetDateTime,
    /// The staff member's email, or none for the system.
    pub actor: Option<String>,
    pub action: String,
    pub target: Option<String>,
    pub detail: serde_json::Value,
}

#[utoipa::path(get, path = "/staff/audit", tag = "audit", params(Page), responses((status = 200, body = Vec<AuditOut>), (status = "4XX", body = Problem)))]
pub async fn page(
    State(state): State<StaffState>,
    _: Staff,
    Query(p): Query<Page>,
) -> Result<Json<Vec<AuditOut>>, ApiError> {
    let lines = state.store.audit_page(p.before).await?;
    Ok(Json(
        lines
            .into_iter()
            .map(|l| AuditOut {
                id: l.id,
                at: l.at,
                actor: l.actor,
                action: l.action,
                target: l.target,
                detail: l.detail,
            })
            .collect(),
    ))
}
