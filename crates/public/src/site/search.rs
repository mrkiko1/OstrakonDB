//! The home page's search box: exact lookups only, limited per address, so the database cannot be
//! listed without a key.

use axum::Json;
use axum::extract::{Query, State};
use ostrakon_domain::{Domain, EntryKind, Sha256, Url};
use ostrakon_store::Counts;
use ostrakon_web::{ApiError, Body, ClientIp, Problem};
use serde::{Deserialize, Serialize};

use super::per_ip;
use crate::PublicState;
use crate::dto::{EntryOut, NearOut};
use crate::v1::lookup::{ImageQuery, image_lookup};

#[derive(Debug, Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
pub struct Search {
    /// A domain, a link, or a file's SHA-256.
    pub q: String,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct Found {
    #[serde(rename = "type")]
    pub kind: EntryKind,
    /// What was compared, in its normalized form.
    pub shown: String,
    pub entry: Option<EntryOut>,
    pub near: Vec<NearOut>,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct Stats {
    pub domains: i64,
    pub urls: i64,
    pub images: i64,
}

#[utoipa::path(get, path = "/site/search", tag = "search", params(Search), responses((status = 200, body = Found), (status = "4XX", body = Problem)))]
pub async fn search(
    State(state): State<PublicState>,
    ip: ClientIp,
    Query(q): Query<Search>,
) -> Result<Json<Found>, ApiError> {
    per_ip(&state, ip)?;
    let q = q.q.trim();
    let bad = |e: ostrakon_domain::ParseError| ApiError::BadRequest(e.to_string());
    if q.len() == 64 && q.bytes().all(|b| b.is_ascii_hexdigit()) {
        let sha: Sha256 = q.parse().map_err(|_| ApiError::BadRequest("That is not a SHA-256 hash.".into()))?;
        let entry = state.store.find_image(sha).await?;
        return Ok(Json(Found {
            kind: EntryKind::Image,
            shown: sha.to_string(),
            entry: entry.as_ref().map(EntryOut::from),
            near: Vec::new(),
        }));
    }
    if q.contains('/') {
        let url = if q.contains("://") { Url::parse(q) } else { Url::parse(&format!("https://{q}")) }.map_err(bad)?;
        let entry = state.store.find_url(&url).await?;
        // a link is also covered by a listing of its host
        let entry = match entry {
            Some(e) => Some(e),
            None => state.store.find_domain(url.host()).await?,
        };
        return Ok(Json(Found {
            kind: EntryKind::Url,
            shown: url.to_string(),
            entry: entry.as_ref().map(EntryOut::from),
            near: Vec::new(),
        }));
    }
    let domain = Domain::parse(q).map_err(bad)?;
    let entry = state.store.find_domain(&domain).await?;
    Ok(Json(Found {
        kind: EntryKind::Domain,
        shown: domain.to_string(),
        entry: entry.as_ref().map(EntryOut::from),
        near: Vec::new(),
    }))
}

/// A dropped image, hashed in the browser: only the hashes are sent, never the file.
#[utoipa::path(post, path = "/site/search/image", tag = "search", request_body = ImageQuery, responses((status = 200, body = Found), (status = "4XX", body = Problem)))]
pub async fn image(
    State(state): State<PublicState>,
    ip: ClientIp,
    Body(q): Body<ImageQuery>,
) -> Result<Json<Found>, ApiError> {
    per_ip(&state, ip)?;
    let shown = q.sha256.clone().unwrap_or_default();
    let lookup =
        image_lookup(&state.store, q.sha256.as_deref(), q.dhash.as_deref()).await?.map_err(ApiError::BadRequest)?;
    Ok(Json(Found { kind: EntryKind::Image, shown, entry: lookup.entry, near: lookup.near }))
}

#[utoipa::path(get, path = "/site/stats", tag = "search", responses((status = 200, body = Stats)))]
pub async fn stats(State(state): State<PublicState>) -> Result<Json<Stats>, ApiError> {
    let Counts { domains, urls, images } = state.store.counts().await?;
    Ok(Json(Stats { domains, urls, images }))
}
