//! The home page's search box: exact lookups only, limited per address, so the database cannot be
//! listed without a key.

use axum::Json;
use axum::extract::State;
use ostrakon_domain::{Domain, EntryKind, Sha256, Url};
use ostrakon_web::{ApiError, Body, ClientIp, Problem};
use serde::{Deserialize, Serialize};

use super::per_ip;
use crate::dto::{EntryOut, Lookup, NearOut};
use crate::v1::lookup::ImageQuery;
use crate::{PublicState, answer};

#[derive(Debug, Deserialize, utoipa::ToSchema)]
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
    /// Where a short link leads, when that is what was checked.
    pub resolved: Option<String>,
}

impl Found {
    fn new(kind: EntryKind, shown: String, lookup: Lookup) -> Self {
        Self { kind, shown, entry: lookup.entry, near: lookup.near, resolved: lookup.resolved }
    }
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct Stats {
    pub domains: u32,
    pub urls: u32,
    pub images: u32,
}

/// The query goes in the body, so a searched link stays out of every log on the way.
#[utoipa::path(post, path = "/site/search", tag = "search", request_body = Search, responses((status = 200, body = Found), (status = "4XX", body = Problem)))]
pub async fn search(
    State(state): State<PublicState>,
    ip: ClientIp,
    Body(q): Body<Search>,
) -> Result<Json<Found>, ApiError> {
    per_ip(&state, ip)?;
    let q = q.q.trim();
    let bad = |e: ostrakon_domain::ParseError| ApiError::BadRequest(e.to_string());
    if q.len() == 64 && q.bytes().all(|b| b.is_ascii_hexdigit()) {
        let sha: Sha256 = q.parse().map_err(|_| ApiError::BadRequest("That is not a SHA-256 hash.".into()))?;
        let shown = sha.to_string();
        let lookup = answer::image(&state.index, Some(&shown), None, None).map_err(ApiError::BadRequest)?;
        return Ok(Json(Found::new(EntryKind::Image, shown, lookup)));
    }
    if q.contains('/') {
        let url = if q.contains("://") { Url::parse(q) } else { Url::parse(&format!("https://{q}")) }.map_err(bad)?;
        let lookup = answer::url_following(&state, &url).await;
        return Ok(Json(Found::new(EntryKind::Url, url.to_string(), lookup)));
    }
    let domain = Domain::parse(q).map_err(bad)?;
    let lookup = answer::domain(&state.index, &domain);
    Ok(Json(Found::new(EntryKind::Domain, domain.to_string(), lookup)))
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
    let lookup = answer::image(&state.index, q.sha256.as_deref(), q.dhash.as_deref(), q.max_distance)
        .map_err(ApiError::BadRequest)?;
    Ok(Json(Found::new(EntryKind::Image, shown, lookup)))
}

#[utoipa::path(get, path = "/site/stats", tag = "search", responses((status = 200, body = Stats)))]
pub async fn stats(State(state): State<PublicState>) -> Json<Stats> {
    let [domains, urls, images] = state.index.current().counts();
    Json(Stats { domains, urls, images })
}
