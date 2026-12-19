use std::net::{IpAddr, SocketAddr};

use axum::extract::{ConnectInfo, FromRef, FromRequestParts};
use axum::http::request::Parts;

use crate::ApiError;

/// Whether the server sits behind Cloudflare, whose `CF-Connecting-IP` header then names the client.
/// Without a proxy that header is anyone's to forge, so it is ignored.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrustProxy(pub bool);

/// The address a request came from, for limits on anonymous requests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClientIp(pub IpAddr);

impl<S: Send + Sync> FromRequestParts<S> for ClientIp
where
    TrustProxy: FromRef<S>,
{
    type Rejection = ApiError;

    /// Reads only the request itself, so it answers at once.
    fn from_request_parts(parts: &mut Parts, state: &S) -> impl Future<Output = Result<Self, ApiError>> + Send {
        let forwarded = TrustProxy::from_ref(state)
            .0
            .then(|| parts.headers.get("cf-connecting-ip").and_then(|v| v.to_str().ok()).and_then(|v| v.parse().ok()))
            .flatten();
        let peer = parts.extensions.get::<ConnectInfo<SocketAddr>>().map(|ConnectInfo(addr)| addr.ip());
        std::future::ready(
            forwarded
                .or(peer)
                .map(Self)
                .ok_or_else(|| ApiError::internal("the server was started without connection info")),
        )
    }
}
