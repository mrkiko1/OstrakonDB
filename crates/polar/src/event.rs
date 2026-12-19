use ostrakon_domain::{Interval, SubscriptionStatus};
use serde::Deserialize;
use time::OffsetDateTime;
use uuid::Uuid;

/// A subscription's whole state as a delivery carries it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubscriptionEvent {
    pub polar_id: String,
    /// Our account, from the external customer id or the checkout's metadata.
    pub account: Option<Uuid>,
    pub status: SubscriptionStatus,
    pub interval: Option<Interval>,
    pub current_period_end: Option<OffsetDateTime>,
    pub cancel_at_period_end: bool,
    /// When Polar last changed it, so an older delivery never overwrites a newer one.
    pub modified_at: OffsetDateTime,
}

/// What a delivery is about. Everything but subscriptions is acknowledged and ignored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    Subscription(SubscriptionEvent),
    Other(String),
}

#[derive(Deserialize)]
struct Envelope {
    #[serde(rename = "type")]
    kind: String,
    data: serde_json::Value,
}

#[derive(Deserialize)]
struct Data {
    id: String,
    status: SubscriptionStatus,
    recurring_interval: Option<Interval>,
    #[serde(default, with = "time::serde::rfc3339::option")]
    current_period_end: Option<OffsetDateTime>,
    #[serde(default)]
    cancel_at_period_end: bool,
    #[serde(default, with = "time::serde::rfc3339::option")]
    modified_at: Option<OffsetDateTime>,
    #[serde(with = "time::serde::rfc3339")]
    created_at: OffsetDateTime,
    customer: Option<Customer>,
    #[serde(default)]
    metadata: serde_json::Map<String, serde_json::Value>,
}

#[derive(Deserialize)]
struct Customer {
    external_id: Option<String>,
}

impl Event {
    pub fn parse(body: &[u8]) -> Result<Self, serde_json::Error> {
        let envelope: Envelope = serde_json::from_slice(body)?;
        if !envelope.kind.starts_with("subscription.") {
            return Ok(Self::Other(envelope.kind));
        }
        let d: Data = serde_json::from_value(envelope.data)?;
        let external = d.customer.and_then(|c| c.external_id);
        let from_metadata = d.metadata.get("account_id").and_then(|v| v.as_str()).map(str::to_owned);
        Ok(Self::Subscription(SubscriptionEvent {
            polar_id: d.id,
            account: external.or(from_metadata).and_then(|s| s.parse().ok()),
            status: d.status,
            interval: d.recurring_interval,
            current_period_end: d.current_period_end,
            cancel_at_period_end: d.cancel_at_period_end,
            modified_at: d.modified_at.unwrap_or(d.created_at),
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_subscription_update() {
        let account = Uuid::now_v7();
        let body = serde_json::json!({
            "type": "subscription.updated",
            "data": {
                "id": "sub_1", "status": "active", "recurring_interval": "year",
                "current_period_end": "2027-12-19T10:00:00Z", "cancel_at_period_end": true,
                "modified_at": "2026-12-19T10:00:05Z", "created_at": "2026-12-19T10:00:00Z",
                "customer": { "external_id": account.to_string() }, "metadata": {}
            }
        });
        let Event::Subscription(s) = Event::parse(body.to_string().as_bytes()).unwrap() else { panic!() };
        assert_eq!(
            (s.account, s.status, s.interval, s.cancel_at_period_end),
            (Some(account), SubscriptionStatus::Active, Some(Interval::Year), true)
        );
        assert_eq!(Event::parse(br#"{"type":"order.paid","data":{}}"#).unwrap(), Event::Other("order.paid".into()));
        assert!(Event::parse(br#"{"type":"subscription.updated","data":{"id":"x","status":"gone"}}"#).is_err());
    }
}
