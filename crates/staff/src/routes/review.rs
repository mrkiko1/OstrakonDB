//! The review queue: one item at a time, held for ten minutes, decided with one key.

use axum::Json;
use axum::extract::{Path, State};
use axum::response::Response;
use ostrakon_domain::{ActorKind, Category, Domain, EntryKind, Status, Url, Verdict, defang, lookalike};
use ostrakon_store::{Decision, QueueItem, ReviewError};
use ostrakon_web::{ApiError, Body, Problem};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::StaffState;
use crate::session::Staff;

/// Where illegal content is reported, shown after the reviewer marks it.
const REPORT: &str = "Report it to Dyzurnet.pl at https://dyzurnet.pl. The image and the entry are deleted; only an audit line without the hash is kept.";

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct Item {
    pub id: Uuid,
    #[serde(rename = "type")]
    pub kind: EntryKind,
    /// Defanged, so it cannot be clicked or opened from here.
    pub title: String,
    pub category: Category,
    /// A second look: one reviewer confirmed it, a second makes it verified.
    pub second_look: bool,
    pub sent_by: String,
    /// Hours until the image copy is deleted.
    pub hours_left: Option<i64>,
    pub text_read: Option<String>,
    pub qr_target: Option<String>,
    pub sha256: Option<String>,
    pub dhash: Option<String>,
    /// The link has something that looks like a Discord ID or a token in it.
    pub needs_care: bool,
    /// The brand the domain is disguised as with look-alike characters.
    pub lookalike_of: Option<&'static str>,
    pub held: bool,
}

impl From<QueueItem> for Item {
    fn from(q: QueueItem) -> Self {
        let needs_care = q.kind == EntryKind::Url
            && q.value
                .as_deref()
                .and_then(|v| Url::parse(&format!("https://{v}")).ok())
                // the stored form again, so a kept query is looked at too
                .is_some_and(|u| u.keeping_query().needs_care());
        let host = q.value.as_deref().and_then(|v| match q.kind {
            EntryKind::Domain => Domain::parse(v).ok(),
            EntryKind::Url => Url::parse(&format!("https://{v}")).ok().map(|u| u.host().clone()),
            EntryKind::Image => None,
        });
        let lookalike_of = host.as_ref().and_then(lookalike);
        let title = match (&q.value, q.kind) {
            (Some(v), _) => defang(v),
            (None, _) => "Image".to_owned(),
        };
        Self {
            id: q.id,
            kind: q.kind,
            title,
            category: q.category,
            second_look: q.status == Status::Confirmed,
            sent_by: q.sent_by,
            hours_left: q.delete_after.map(|d| (d - OffsetDateTime::now_utc()).whole_hours().max(0)),
            text_read: q.text_read,
            qr_target: q.qr_target.as_deref().map(defang),
            sha256: q.sha256.map(|s| data_encoding::HEXLOWER.encode(&s)),
            dhash: q.dhash.map(|d| format!("{:016x}", d.cast_unsigned())),
            needs_care,
            lookalike_of,
            held: q.held,
        }
    }
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct RecentOut {
    pub id: Uuid,
    #[serde(rename = "type")]
    pub kind: EntryKind,
    pub title: String,
    pub verdict: Verdict,
    #[serde(with = "time::serde::rfc3339")]
    pub at: OffsetDateTime,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct Overview {
    pub waiting: i64,
    pub deleting_within_a_day: i64,
    pub open_appeals: i64,
    /// Decisions per day for the last 30 days, ending today.
    pub decisions: Vec<i64>,
    pub recent: Vec<RecentOut>,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
#[serde(tag = "decision", rename_all = "lowercase")]
pub enum DecisionIn {
    Confirm { category: Category },
    Reject,
    Explicit,
    Illegal,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct DecidedOut {
    /// The entry's status now, or none when it was deleted.
    pub status: Option<Status>,
    /// What to do next, after illegal content.
    pub report: Option<String>,
}

#[utoipa::path(get, path = "/staff/overview", tag = "review", responses((status = 200, body = Overview), (status = "4XX", body = Problem)))]
pub async fn overview(State(state): State<StaffState>, _: Staff) -> Result<Json<Overview>, ApiError> {
    let counts = state.store.review_stats().await?;
    let recent = state
        .store
        .recent_decisions()
        .await?
        .into_iter()
        .map(|r| RecentOut {
            id: r.id,
            kind: r.kind,
            title: r.value.as_deref().map_or_else(|| "Image".to_owned(), defang),
            verdict: r.verdict,
            at: r.created_at,
        })
        .collect();
    Ok(Json(Overview {
        waiting: counts.waiting,
        deleting_within_a_day: counts.deleting_within_a_day,
        open_appeals: counts.open_appeals,
        decisions: counts.decisions,
        recent,
    }))
}

#[utoipa::path(get, path = "/staff/queue", tag = "review", responses((status = 200, body = Vec<Item>), (status = "4XX", body = Problem)))]
pub async fn queue(State(state): State<StaffState>, Staff(s): Staff) -> Result<Json<Vec<Item>>, ApiError> {
    Ok(Json(state.store.queue(s.account_id).await?.into_iter().map(Item::from).collect()))
}

/// Holds an item for this reviewer, so nobody else decides it meanwhile.
#[utoipa::path(post, path = "/staff/queue/{id}/claim", tag = "review", params(("id" = Uuid, Path)), responses((status = 204), (status = "4XX", body = Problem)))]
pub async fn claim(
    State(state): State<StaffState>,
    Staff(s): Staff,
    Path(id): Path<Uuid>,
) -> Result<axum::http::StatusCode, ApiError> {
    if !state.store.claim(id, s.account_id).await? {
        return Err(ApiError::Conflict("Another reviewer has this item open. Pick another.".into()));
    }
    Ok(axum::http::StatusCode::NO_CONTENT)
}

/// The image, for the reviewer holding the item. Every view is in the audit log.
#[utoipa::path(get, path = "/staff/queue/{id}/image", tag = "review", params(("id" = Uuid, Path)), responses((status = 200, content_type = "image/jpeg"), (status = "4XX", body = Problem)))]
pub async fn image(
    State(state): State<StaffState>,
    Staff(s): Staff,
    Path(id): Path<Uuid>,
) -> Result<Response, ApiError> {
    if !state.store.claim(id, s.account_id).await? {
        return Err(ApiError::Conflict("Another reviewer has this item open.".into()));
    }
    let file = state.store.evidence_of(id).await?;
    state.store.audit(Some(s.account_id), "evidence.view", Some(&id.to_string()), serde_json::json!({})).await?;
    super::image(&state, file).await
}

#[utoipa::path(post, path = "/staff/queue/{id}/decide", tag = "review", params(("id" = Uuid, Path)), request_body = DecisionIn,
    responses((status = 200, body = DecidedOut), (status = "4XX", body = Problem)))]
pub async fn decide(
    State(state): State<StaffState>,
    Staff(s): Staff,
    Path(id): Path<Uuid>,
    Body(d): Body<DecisionIn>,
) -> Result<Json<DecidedOut>, ApiError> {
    let decision = match d {
        DecisionIn::Confirm { category } => Decision::Confirm(category),
        DecisionIn::Reject => Decision::Reject,
        DecisionIn::Explicit => Decision::Explicit,
        DecisionIn::Illegal => Decision::Illegal,
    };
    let decided = state.store.decide(id, s.account_id, ActorKind::Human, decision).await.map_err(|e| match e {
        ReviewError::NotFound => ApiError::NotFound("That item no longer exists."),
        ReviewError::Database(e) => e.into(),
        other => ApiError::Conflict(other.to_string()),
    })?;
    if let Some(file) = decided.deleted_file {
        // the row is gone; a file left by a failure here is removed by the worker's sweep
        if let Err(e) = state.evidence.delete(&file).await {
            tracing::error!(error = %e, "review copy not deleted");
        }
    }
    let report = (decision == Decision::Illegal).then(|| REPORT.to_owned());
    Ok(Json(DecidedOut { status: decided.status, report }))
}
