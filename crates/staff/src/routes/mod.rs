pub mod appeals;
pub mod audit;
pub mod auth;
pub mod entries;
pub mod hosts;
pub mod review;
pub mod submitters;

use axum::http::header;
use axum::response::{IntoResponse, Response};
use ostrakon_web::ApiError;

use crate::StaffState;

/// A decrypted review copy, never cached, shown only as an image.
pub(crate) async fn image(
    state: &StaffState,
    file: Option<ostrakon_store::EvidenceFile>,
) -> Result<Response, ApiError> {
    let file = file.ok_or(ApiError::Gone("The image was deleted: it is kept at most 72 hours."))?;
    let bytes = state.evidence.read(&file.file_name, &file.sealed_key).await.map_err(ApiError::internal)?;
    let headers = [
        (header::CONTENT_TYPE, file.media_type),
        (header::CACHE_CONTROL, "no-store".to_owned()),
        (header::CONTENT_SECURITY_POLICY, "default-src 'none'; sandbox".to_owned()),
    ];
    Ok((headers, bytes).into_response())
}
