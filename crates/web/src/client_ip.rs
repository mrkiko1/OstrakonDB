use std::net::{IpAddr, Ipv6Addr, SocketAddr};

use axum::extract::{ConnectInfo, FromRef, FromRequestParts};
use axum::http::request::Parts;

use crate::ApiError;

/// Whether the server sits behind Cloudflare, whose `CF-Connecting-IP` header then names the client.
/// Without a proxy that header is anyone's to forge, so it is ignored.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrustProxy(pub bool);

/// The address a request came from, for limits on anonymous requests. An IPv6 address is cut to its
/// /64, the block one subscriber holds, so hopping within it buys nothing.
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
                .map(|ip| Self(network(ip)))
                .ok_or_else(|| ApiError::internal("the server was started without connection info")),
        )
    }
}

fn network(ip: IpAddr) -> IpAddr {
    match ip.to_canonical() {
        IpAddr::V6(v6) => IpAddr::V6(Ipv6Addr::from_bits(v6.to_bits() & !u128::from(u64::MAX))),
        v4 @ IpAddr::V4(_) => v4,
    }
}

#[cfg(test)]
mod tests {
    use super::network;

    #[test]
    fn one_subscriber_is_one_address() {
        let of = |s: &str| network(s.parse().unwrap()).to_string();
        assert_eq!(of("2001:db8:1:2:aaaa::1"), of("2001:db8:1:2:ffff::9"));
        assert_ne!(of("2001:db8:1:2::1"), of("2001:db8:1:3::1"));
        assert_eq!(of("::ffff:203.0.113.7"), "203.0.113.7");
    }
}
