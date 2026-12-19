//! Standard Webhooks signatures, as Polar sends them: HMAC-SHA256 over `id.timestamp.body`.

use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;

/// How far a delivery's timestamp may be from now.
const TOLERANCE: i64 = 300;

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum WebhookError {
    #[error("a webhook header is missing or malformed")]
    Header,
    #[error("the webhook signature does not match")]
    Signature,
    #[error("the webhook timestamp is more than five minutes away")]
    Stale,
}

/// Checks a delivery. `secret` is the webhook secret as Polar shows it; Polar signs with its UTF-8
/// bytes. `signatures` is the `webhook-signature` header: space separated `v1,<base64>` values.
pub fn verify(
    secret: &str,
    id: &str,
    timestamp: &str,
    signatures: &str,
    body: &[u8],
    now: i64,
) -> Result<(), WebhookError> {
    let sent: i64 = timestamp.parse().map_err(|_| WebhookError::Header)?;
    if id.is_empty() || id.len() > 200 {
        return Err(WebhookError::Header);
    }
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).map_err(|_| WebhookError::Header)?;
    mac.update(format!("{id}.{timestamp}.").as_bytes());
    mac.update(body);
    let matched = signatures
        .split(' ')
        .filter_map(|s| s.strip_prefix("v1,"))
        .any(|s| data_encoding::BASE64.decode(s.as_bytes()).is_ok_and(|sig| mac.clone().verify_slice(&sig).is_ok()));
    if !matched {
        return Err(WebhookError::Signature);
    }
    if (now - sent).abs() > TOLERANCE {
        return Err(WebhookError::Stale);
    }
    Ok(())
}

#[cfg(test)]
pub(crate) fn sign(secret: &str, id: &str, timestamp: i64, body: &[u8]) -> String {
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).unwrap();
    mac.update(format!("{id}.{timestamp}.").as_bytes());
    mac.update(body);
    format!("v1,{}", data_encoding::BASE64.encode(&mac.finalize().into_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_signed_fresh_deliveries_only() {
        let body = br#"{"type":"subscription.active"}"#;
        let good = sign("polar_whs_test", "msg_1", 1_000, body);
        assert_eq!(verify("polar_whs_test", "msg_1", "1000", &format!("v1,AAAA {good}"), body, 1_100), Ok(()));
        assert_eq!(verify("polar_whs_other", "msg_1", "1000", &good, body, 1_100), Err(WebhookError::Signature));
        assert_eq!(verify("polar_whs_test", "msg_2", "1000", &good, body, 1_100), Err(WebhookError::Signature));
        assert_eq!(verify("polar_whs_test", "msg_1", "1000", &good, b"{}", 1_100), Err(WebhookError::Signature));
        assert_eq!(verify("polar_whs_test", "msg_1", "1000", &good, body, 2_000), Err(WebhookError::Stale));
        assert_eq!(verify("polar_whs_test", "msg_1", "soon", &good, body, 1_100), Err(WebhookError::Header));
    }
}
