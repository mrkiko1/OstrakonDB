//! The feed: a signed manifest, snapshot files, and the numbered changes since any point.

use axum::Json;
use axum::body::Body as HttpBody;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderValue, header};
use axum::response::{IntoResponse, Response};
use ostrakon_feed::SIGNATURE_HEADER;
use ostrakon_web::{ApiError, Problem};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::PublicState;
use crate::key::{Counted, Key};

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct SnapshotOut {
    pub id: Uuid,
    /// Every change up to this number is in it.
    pub seq: i64,
    pub url: String,
    pub sha256: String,
    pub bytes: i64,
    pub entries: i64,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
}

/// Where to start syncing. Signed, with the time it was made.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct Manifest {
    pub latest: i64,
    pub key_id: String,
    /// Newest first.
    pub snapshots: Vec<SnapshotOut>,
    pub changes: String,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct Changes {
    /// Lines in order: `{"seq", "op": "upsert", ...entry}` or `{"seq", "op": "remove", "id"}`.
    pub changes: Vec<serde_json::Value>,
    pub latest: i64,
    /// More lines wait: ask again after the last one.
    pub more: bool,
}

#[derive(Debug, Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
pub struct After {
    /// The last number you applied; 0 to start from the beginning.
    #[serde(default)]
    pub after: i64,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct FeedKey {
    pub key_id: String,
    pub algorithm: &'static str,
    /// The Ed25519 public key in base64.
    pub public_key: String,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct FeedKeys {
    pub keys: Vec<FeedKey>,
}

/// A JSON body signed with the feed key and the time of signing.
fn signed(state: &PublicState, body: &impl Serialize) -> Result<Response, ApiError> {
    let bytes = serde_json::to_vec(body).map_err(ApiError::internal)?;
    let signature = state.signer.header(&bytes, OffsetDateTime::now_utc().unix_timestamp());
    let mut response = ([(header::CONTENT_TYPE, "application/json")], bytes).into_response();
    let value = HeaderValue::from_str(&signature).map_err(ApiError::internal)?;
    response.headers_mut().insert(SIGNATURE_HEADER, value);
    Ok(response)
}

#[utoipa::path(get, path = "/v1/feed/manifest", tag = "feed",
    responses((status = 200, body = Manifest), (status = "4XX", body = Problem)), security(("key" = [])))]
pub async fn manifest(State(state): State<PublicState>, key: Key) -> Result<Counted<Response>, ApiError> {
    let remaining = key.charge(&state, 1).await?;
    let (latest, _) = state.store.feed_head().await?;
    let snapshots = state
        .store
        .snapshots()
        .await?
        .into_iter()
        .map(|s| SnapshotOut {
            url: format!("/v1/feed/snapshots/{}", s.id),
            id: s.id,
            seq: s.seq,
            sha256: data_encoding::HEXLOWER.encode(&s.sha256),
            bytes: s.bytes,
            entries: s.entries,
            created_at: s.created_at,
        })
        .collect();
    let manifest =
        Manifest { latest, key_id: state.signer.key_id().to_owned(), snapshots, changes: "/v1/feed/changes".into() };
    Ok(Counted(remaining, signed(&state, &manifest)?))
}

#[utoipa::path(get, path = "/v1/feed/changes", tag = "feed", params(After),
    responses((status = 200, body = Changes), (status = 410, body = Problem), (status = "4XX", body = Problem)), security(("key" = [])))]
pub async fn changes(
    State(state): State<PublicState>,
    key: Key,
    Query(q): Query<After>,
) -> Result<Counted<Response>, ApiError> {
    let remaining = key.charge(&state, 1).await?;
    if q.after < 0 {
        return Err(ApiError::BadRequest("after must be 0 or more.".into()));
    }
    let oldest = state.store.snapshots().await?.last().map(|s| s.seq);
    // 0 replays the whole log, which is never cut: a new consumer needs nothing else
    if q.after > 0 && oldest.is_some_and(|oldest| q.after < oldest) {
        return Err(ApiError::Gone(
            "You are further behind than the oldest snapshot. Load the latest snapshot, then ask again.",
        ));
    }
    let lines = state.store.changes_after(q.after).await?;
    let (latest, _) = state.store.feed_head().await?;
    let more = lines.last().is_some_and(|(seq, _)| *seq < latest);
    let body = Changes { changes: lines.into_iter().map(|(_, line)| line).collect(), latest, more };
    Ok(Counted(remaining, signed(&state, &body)?))
}

/// The file is zstd compressed JSON Lines, one entry per line. Check its SHA-256 against the
/// signed manifest.
#[utoipa::path(get, path = "/v1/feed/snapshots/{id}", tag = "feed", params(("id" = Uuid, Path)),
    responses((status = 200, content_type = "application/zstd"), (status = "4XX", body = Problem)), security(("key" = [])))]
pub async fn snapshot(
    State(state): State<PublicState>,
    key: Key,
    Path(id): Path<Uuid>,
) -> Result<Counted<Response>, ApiError> {
    let remaining = key.charge(&state, 1).await?;
    let found = state.store.snapshots().await?.into_iter().find(|s| s.id == id);
    let snapshot = found.ok_or(ApiError::NotFound("No such snapshot. Read the manifest for the current ones."))?;
    let file =
        tokio::fs::File::open(state.config.snapshot_dir.join(&snapshot.file_name)).await.map_err(ApiError::internal)?;
    let body = HttpBody::from_stream(tokio_util::io::ReaderStream::new(file));
    let headers = [
        (header::CONTENT_TYPE, "application/zstd".to_owned()),
        (header::CONTENT_LENGTH, snapshot.bytes.to_string()),
        (header::CACHE_CONTROL, "private, max-age=3600".to_owned()),
    ];
    Ok(Counted(remaining, (headers, body).into_response()))
}

/// The keys feed responses are signed with. Pin the one the manifest names.
#[utoipa::path(get, path = "/v1/feed/keys", tag = "feed", responses((status = 200, body = FeedKeys)))]
pub async fn keys(State(state): State<PublicState>) -> Json<FeedKeys> {
    Json(FeedKeys {
        keys: vec![FeedKey {
            key_id: state.signer.key_id().to_owned(),
            algorithm: "ed25519",
            public_key: state.signer.public_key(),
        }],
    })
}
