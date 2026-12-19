//! Lookups. Each counts against the account's limits; a batch counts once against the second and
//! the minute and once per item against the month.

use axum::Json;
use axum::extract::{Path, State};
use ostrakon_domain::{DHash, Domain, Sha256, Url};
use ostrakon_store::Store;
use ostrakon_web::{ApiError, Body, Problem};
use serde::Deserialize;

use crate::PublicState;
use crate::dto::{Lookup, NearOut};
use crate::key::{Counted, Key};

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct UrlQuery {
    /// The full link, with its scheme.
    pub url: String,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct ImageQuery {
    /// The file's SHA-256 in hex.
    pub sha256: Option<String>,
    /// The image's dHash in hex, for near matches.
    pub dhash: Option<String>,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum BatchItem {
    Domain { value: String },
    Url { value: String },
    Image { sha256: Option<String>, dhash: Option<String> },
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct Batch {
    pub items: Vec<BatchItem>,
}

/// One answer per item, in order. An item that could not be read has `error` instead.
#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
pub struct BatchAnswer {
    #[serde(flatten)]
    pub lookup: Option<Lookup>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
pub struct BatchAnswers {
    pub results: Vec<BatchAnswer>,
}

#[utoipa::path(get, path = "/v1/domains/{domain}", tag = "lookup", params(("domain" = String, Path)),
    responses((status = 200, body = Lookup), (status = "4XX", body = Problem)), security(("key" = [])))]
pub async fn domain(
    State(state): State<PublicState>,
    key: Key,
    Path(domain): Path<String>,
) -> Result<Counted<Json<Lookup>>, ApiError> {
    let remaining = key.charge(&state, 1).await?;
    let domain = Domain::parse(&domain).map_err(|e| ApiError::BadRequest(e.to_string()))?;
    Ok(Counted(remaining, Json(Lookup::of(state.store.find_domain(&domain).await?.as_ref()))))
}

/// The link goes in the body, so it stays out of every log on the way.
#[utoipa::path(post, path = "/v1/urls/lookup", tag = "lookup", request_body = UrlQuery,
    responses((status = 200, body = Lookup), (status = "4XX", body = Problem)), security(("key" = [])))]
pub async fn url(
    State(state): State<PublicState>,
    key: Key,
    Body(q): Body<UrlQuery>,
) -> Result<Counted<Json<Lookup>>, ApiError> {
    let remaining = key.charge(&state, 1).await?;
    let url = Url::parse(&q.url).map_err(|e| ApiError::BadRequest(e.to_string()))?;
    Ok(Counted(remaining, Json(Lookup::of(state.store.find_url(&url).await?.as_ref()))))
}

#[utoipa::path(post, path = "/v1/images/lookup", tag = "lookup", request_body = ImageQuery,
    responses((status = 200, body = Lookup), (status = "4XX", body = Problem)), security(("key" = [])))]
pub async fn image(
    State(state): State<PublicState>,
    key: Key,
    Body(q): Body<ImageQuery>,
) -> Result<Counted<Json<Lookup>>, ApiError> {
    let remaining = key.charge(&state, 1).await?;
    let lookup =
        image_lookup(&state.store, q.sha256.as_deref(), q.dhash.as_deref()).await?.map_err(ApiError::BadRequest)?;
    Ok(Counted(remaining, Json(lookup)))
}

#[utoipa::path(post, path = "/v1/lookup", tag = "lookup", request_body = Batch,
    responses((status = 200, body = BatchAnswers), (status = "4XX", body = Problem)), security(("key" = [])))]
pub async fn batch(
    State(state): State<PublicState>,
    key: Key,
    Body(batch): Body<Batch>,
) -> Result<Counted<Json<BatchAnswers>>, ApiError> {
    let max = key.0.plan.limits().per_batch;
    let items = u32::try_from(batch.items.len()).unwrap_or(u32::MAX);
    if items == 0 || items > max {
        return Err(ApiError::BadRequest(format!("Send between 1 and {max} items in one batch.")));
    }
    let remaining = key.charge(&state, items).await?;
    let mut results = Vec::with_capacity(batch.items.len());
    for item in &batch.items {
        let answer = match item {
            BatchItem::Domain { value } => match Domain::parse(value) {
                Ok(d) => Ok(Lookup::of(state.store.find_domain(&d).await?.as_ref())),
                Err(e) => Err(e.to_string()),
            },
            BatchItem::Url { value } => match Url::parse(value) {
                Ok(u) => Ok(Lookup::of(state.store.find_url(&u).await?.as_ref())),
                Err(e) => Err(e.to_string()),
            },
            BatchItem::Image { sha256, dhash } => {
                image_lookup(&state.store, sha256.as_deref(), dhash.as_deref()).await?
            }
        };
        results.push(match answer {
            Ok(lookup) => BatchAnswer { lookup: Some(lookup), error: None },
            Err(error) => BatchAnswer { lookup: None, error: Some(error) },
        });
    }
    Ok(Counted(remaining, Json(BatchAnswers { results })))
}

/// An exact match by file hash and near matches by dHash. The inner error is a reason to show.
pub(crate) async fn image_lookup(
    store: &Store,
    sha256: Option<&str>,
    dhash: Option<&str>,
) -> Result<Result<Lookup, String>, ApiError> {
    if sha256.is_none() && dhash.is_none() {
        return Ok(Err("Send sha256, dhash or both.".into()));
    }
    let Ok(sha256) = sha256.map(str::parse::<Sha256>).transpose() else {
        return Ok(Err("sha256 must be 64 hex digits.".into()));
    };
    let Ok(dhash) = dhash.map(str::parse::<DHash>).transpose() else {
        return Ok(Err("dhash must be 16 hex digits.".into()));
    };
    let entry = match sha256 {
        Some(s) => store.find_image(s).await?,
        None => None,
    };
    let near = match dhash {
        Some(d) => store
            .find_near(d)
            .await?
            .iter()
            .filter(|n| Some(n.entry.id) != entry.as_ref().map(|e| e.id))
            .map(NearOut::from)
            .collect(),
        None => Vec::new(),
    };
    Ok(Ok(Lookup { near, ..Lookup::of(entry.as_ref()) }))
}
