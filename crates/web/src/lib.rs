//! What both HTTP servers share: one error shape, JSON bodies that answer in it, the origin check for
//! cookie routes, security headers, the client's address, session cookies and serving.

mod body;
mod client_ip;
mod cookie;
mod headers;
mod openapi;
mod origin;
mod problem;
mod serve;

pub use axum_extra::extract::cookie::SameSite;
pub use body::Body;
pub use client_ip::{ClientIp, TrustProxy};
pub use cookie::{clear_cookie, session_cookie, session_secret};
pub use headers::security_headers;
pub use openapi::qualify_operation_ids;
pub use origin::{AllowedOrigin, require_origin};
pub use problem::{ApiError, Problem};
pub use serve::{serve, shutdown_signal};
