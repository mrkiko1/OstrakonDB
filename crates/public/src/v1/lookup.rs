//! Lookups. Each counts against the account's limits; a batch counts once against the second and
//! the minute and once per item against the month.

use axum::Json;
use axum::extract::{Path, State};
use ostrakon_domain::{Domain, Url};
use ostrakon_web::{ApiError, Body, Problem};
use serde::Deserialize;

use crate::dto::Lookup;
use crate::key::{Counted, Key};
use crate::{PublicState, answer};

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
    /// How many bits a near match may differ in, 0 to 10. 3 when left out.
    pub max_distance: Option<u32>,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum BatchItem {
    Domain { value: String },
    Url { value: String },
    Image { sha256: Option<String>, dhash: Option<String>, max_distance: Option<u32> },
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
    Ok(Counted(remaining, Json(answer::domain(&state.index, &domain))))
}

/// The link goes in the body, so it stays out of every log on the way. A link on a listed domain
/// matches that domain, and a short link that is not listed is followed to where it leads.
#[utoipa::path(post, path = "/v1/urls/lookup", tag = "lookup", request_body = UrlQuery,
    responses((status = 200, body = Lookup), (status = "4XX", body = Problem)), security(("key" = [])))]
pub async fn url(
    State(state): State<PublicState>,
    key: Key,
    Body(q): Body<UrlQuery>,
) -> Result<Counted<Json<Lookup>>, ApiError> {
    let remaining = key.charge(&state, 1).await?;
    let url = Url::parse(&q.url).map_err(|e| ApiError::BadRequest(e.to_string()))?;
    Ok(Counted(remaining, Json(answer::url_following(&state, &url).await)))
}

#[utoipa::path(post, path = "/v1/images/lookup", tag = "lookup", request_body = ImageQuery,
    responses((status = 200, body = Lookup), (status = "4XX", body = Problem)), security(("key" = [])))]
pub async fn image(
    State(state): State<PublicState>,
    key: Key,
    Body(q): Body<ImageQuery>,
) -> Result<Counted<Json<Lookup>>, ApiError> {
    let remaining = key.charge(&state, 1).await?;
    let lookup = answer::image(&state.index, q.sha256.as_deref(), q.dhash.as_deref(), q.max_distance)
        .map_err(ApiError::BadRequest)?;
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
        let found = match item {
            BatchItem::Domain { value } => match Domain::parse(value) {
                Ok(d) => Ok(answer::domain(&state.index, &d)),
                Err(e) => Err(e.to_string()),
            },
            // a batch never follows short links: hundreds at once would be outbound requests for anyone to aim
            BatchItem::Url { value } => match Url::parse(value) {
                Ok(u) => Ok(answer::url(&state.index, &u)),
                Err(e) => Err(e.to_string()),
            },
            BatchItem::Image { sha256, dhash, max_distance } => {
                answer::image(&state.index, sha256.as_deref(), dhash.as_deref(), *max_distance)
            }
        };
        results.push(match found {
            Ok(lookup) => BatchAnswer { lookup: Some(lookup), error: None },
            Err(error) => BatchAnswer { lookup: None, error: Some(error) },
        });
    }
    Ok(Counted(remaining, Json(BatchAnswers { results })))
}
