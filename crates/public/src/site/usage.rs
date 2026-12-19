//! What the dashboard shows about use: lookups, the feed, and submissions.

use axum::Json;
use axum::extract::State;
use ostrakon_domain::{EntryKind, Status};
use ostrakon_web::{ApiError, Problem};
use serde::Serialize;
use time::{Date, OffsetDateTime};

use crate::PublicState;
use crate::session::Session;

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct Usage {
    pub month: i64,
    /// Lookups per day for the last 30 days, ending today.
    pub daily: Vec<i64>,
    pub first_day: Date,
    pub entries_in_feed: i64,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct FeedStatus {
    pub latest: i64,
    #[serde(with = "time::serde::rfc3339::option")]
    pub published_at: Option<OffsetDateTime>,
    pub key_id: String,
    pub public_key: String,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct SubmissionOut {
    #[serde(rename = "type")]
    pub kind: EntryKind,
    pub value: Option<String>,
    pub status: Status,
    #[serde(with = "time::serde::rfc3339")]
    pub sent_at: OffsetDateTime,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct Submissions {
    /// Whether any of the account's keys may submit.
    pub approved: bool,
    pub recent: Vec<SubmissionOut>,
}

#[utoipa::path(get, path = "/site/usage", tag = "usage", responses((status = 200, body = Usage), (status = "4XX", body = Problem)))]
pub async fn usage(State(state): State<PublicState>, Session(s): Session) -> Result<Json<Usage>, ApiError> {
    let today = OffsetDateTime::now_utc().date();
    let counts = state.store.counts().await?;
    Ok(Json(Usage {
        month: state.store.month_usage(s.account_id).await?,
        daily: state.store.daily_usage(s.account_id).await?,
        first_day: today - time::Duration::days(29),
        entries_in_feed: counts.domains + counts.urls + counts.images,
    }))
}

#[utoipa::path(get, path = "/site/feed", tag = "usage", responses((status = 200, body = FeedStatus), (status = "4XX", body = Problem)))]
pub async fn feed(State(state): State<PublicState>, _: Session) -> Result<Json<FeedStatus>, ApiError> {
    let (latest, published_at) = state.store.feed_head().await?;
    Ok(Json(FeedStatus {
        latest,
        published_at,
        key_id: state.signer.key_id().to_owned(),
        public_key: state.signer.public_key(),
    }))
}

#[utoipa::path(get, path = "/site/submissions", tag = "usage", responses((status = 200, body = Submissions), (status = "4XX", body = Problem)))]
pub async fn submissions(State(state): State<PublicState>, Session(s): Session) -> Result<Json<Submissions>, ApiError> {
    let approved = state.store.keys(s.account_id).await?.iter().any(|k| k.can_submit);
    let recent = state
        .store
        .account_submissions(s.account_id)
        .await?
        .into_iter()
        .map(|r| SubmissionOut { kind: r.kind, value: r.value, status: r.status, sent_at: r.created_at })
        .collect();
    Ok(Json(Submissions { approved, recent }))
}
