//! Submissions and sightings, for keys an admin approved. Everything sent becomes a candidate that a
//! person reviews; nothing is published from here.

use axum::Json;
use axum::extract::{Multipart, State};
use ostrakon_domain::{Category, Domain, Status, Subject, Url};
use ostrakon_store::{IntakeError, NewEvidence, Source, Submission};
use ostrakon_web::{ApiError, Body, Problem};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::key::{Counted, Key};
use crate::{PublicState, review_copy};

/// Longest text read from an image, or QR target, a submitter may attach.
const MAX_NOTE: usize = 2000;

#[derive(Debug, Deserialize, utoipa::ToSchema)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum NewSubmission {
    Domain { value: String, category: Category },
    Url { value: String, category: Category },
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct Submitted {
    pub entry_id: Uuid,
    /// False when it joined an entry that already existed.
    pub created: bool,
    pub status: Status,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct Sighting {
    pub entry_id: Uuid,
}

fn refused(e: IntakeError) -> ApiError {
    match e {
        IntakeError::Refused(r) => ApiError::Conflict(r.to_string()),
        IntakeError::Database(e) => e.into(),
    }
}

#[utoipa::path(post, path = "/v1/submissions", tag = "submit", request_body = NewSubmission,
    responses((status = 200, body = Submitted), (status = "4XX", body = Problem)), security(("key" = [])))]
pub async fn submit(
    State(state): State<PublicState>,
    key: Key,
    Body(s): Body<NewSubmission>,
) -> Result<Counted<Json<Submitted>>, ApiError> {
    key.require_submitter()?;
    let remaining = key.charge(&state, 1).await?;
    let bad = |e: ostrakon_domain::ParseError| ApiError::BadRequest(e.to_string());
    let (subject, category) = match s {
        NewSubmission::Domain { value, category } => (Subject::Domain(Domain::parse(&value).map_err(bad)?), category),
        NewSubmission::Url { value, category } => (Subject::Url(Url::parse(&value).map_err(bad)?), category),
    };
    let done = state
        .store
        .submit(Submission { subject: &subject, category, source: Source::Key(key.0.key_id), evidence: None })
        .await
        .map_err(refused)?;
    Ok(Counted(remaining, Json(Submitted { entry_id: done.entry_id, created: done.created, status: done.status })))
}

/// Multipart: `file` (PNG, JPEG, WebP or GIF, up to 10 MB), `category`, and optionally `text` read
/// from the picture and `qr`, where its QR code leads. The server hashes the file itself.
#[utoipa::path(post, path = "/v1/submissions/image", tag = "submit", request_body(content_type = "multipart/form-data"),
    responses((status = 200, body = Submitted), (status = "4XX", body = Problem)), security(("key" = [])))]
pub async fn submit_image(
    State(state): State<PublicState>,
    key: Key,
    mut form: Multipart,
) -> Result<Counted<Json<Submitted>>, ApiError> {
    key.require_submitter()?;
    let remaining = key.charge(&state, 1).await?;
    let (mut file, mut category, mut text, mut qr) = (None, None, None, None);
    while let Some(field) =
        form.next_field().await.map_err(|_| ApiError::BadRequest("The form could not be read.".into()))?
    {
        let name = field.name().unwrap_or_default().to_owned();
        let bytes = field.bytes().await.map_err(|_| ApiError::TooLarge("Images can be up to 10 MB."))?;
        match name.as_str() {
            "file" => file = Some(bytes),
            "category" => {
                category =
                    Some(note(&bytes, 40)?.parse::<Category>().map_err(|e| ApiError::BadRequest(e.to_string()))?);
            }
            "text" => text = Some(note(&bytes, MAX_NOTE)?),
            "qr" => qr = Some(note(&bytes, MAX_NOTE)?),
            _ => {}
        }
    }
    let file = file.ok_or_else(|| ApiError::BadRequest("Attach the image as the file field.".into()))?;
    let category = category.ok_or_else(|| ApiError::BadRequest("Send a category.".into()))?;
    if !category.takes_images() {
        return Err(ApiError::Conflict(ostrakon_domain::intake::Refusal::AdultBaitImage.to_string()));
    }
    let (hashes, copy) = tokio::task::spawn_blocking(move || review_copy::prepare(&file))
        .await
        .map_err(ApiError::internal)?
        .map_err(|e| ApiError::BadRequest(e.to_string()))?;
    let stored = state.evidence.write(&copy).await.map_err(ApiError::internal)?;
    let evidence = NewEvidence {
        file_name: stored.file_name.clone(),
        sealed_key: stored.sealed_key,
        media_type: review_copy::MEDIA_TYPE,
        text_read: text,
        qr_target: qr,
    };
    let subject = Subject::Image(hashes);
    let outcome = state
        .store
        .submit(Submission { subject: &subject, category, source: Source::Key(key.0.key_id), evidence: Some(evidence) })
        .await;
    if !outcome.as_ref().is_ok_and(|d| d.evidence_kept) {
        state.evidence.delete(&stored.file_name).await.map_err(ApiError::internal)?;
    }
    let done = outcome.map_err(refused)?;
    Ok(Counted(remaining, Json(Submitted { entry_id: done.entry_id, created: done.created, status: done.status })))
}

/// Reports a hit on a published entry, which renews it.
#[utoipa::path(post, path = "/v1/sightings", tag = "submit", request_body = Sighting,
    responses((status = 204), (status = "4XX", body = Problem)), security(("key" = [])))]
pub async fn sighting(
    State(state): State<PublicState>,
    key: Key,
    Body(s): Body<Sighting>,
) -> Result<Counted<axum::http::StatusCode>, ApiError> {
    key.require_submitter()?;
    let remaining = key.charge(&state, 1).await?;
    if !state.store.record_sighting(s.entry_id, key.0.key_id).await? {
        return Err(ApiError::NotFound("No published entry has that id."));
    }
    Ok(Counted(remaining, axum::http::StatusCode::NO_CONTENT))
}

/// Text from a form field: UTF-8, trimmed, bounded, no control characters but line breaks.
fn note(bytes: &[u8], max: usize) -> Result<String, ApiError> {
    let text =
        std::str::from_utf8(bytes).map_err(|_| ApiError::BadRequest("Form fields must be UTF-8 text.".into()))?.trim();
    if text.chars().count() > max {
        return Err(ApiError::BadRequest(format!("A form field can be up to {max} characters.")));
    }
    if text.chars().any(|c| c.is_control() && c != '\n') {
        return Err(ApiError::BadRequest("Form fields cannot contain control characters.".into()));
    }
    Ok(text.to_owned())
}
