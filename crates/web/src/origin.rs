use axum::extract::{FromRef, Request, State};
use axum::http::{Method, header};
use axum::middleware::Next;
use axum::response::Response;

use crate::ApiError;

/// The one origin whose pages may send state-changing requests with a session cookie.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AllowedOrigin(pub String);

/// Refuses any request that could change state unless it comes from the app's own origin. With
/// SameSite=Strict cookies this closes cross-site request forgery from both sides.
pub async fn require_origin<S>(State(state): State<S>, request: Request, next: Next) -> Result<Response, ApiError>
where
    AllowedOrigin: FromRef<S>,
{
    if matches!(*request.method(), Method::GET | Method::HEAD | Method::OPTIONS) {
        return Ok(next.run(request).await);
    }
    let allowed = AllowedOrigin::from_ref(&state);
    let origin = request.headers().get(header::ORIGIN).and_then(|v| v.to_str().ok());
    if origin != Some(allowed.0.as_str()) {
        return Err(ApiError::Forbidden("This request must come from the site itself."));
    }
    Ok(next.run(request).await)
}
