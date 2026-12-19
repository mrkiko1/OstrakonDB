//! Polar, the merchant of record for Partner: checkout links, the customer portal, and the signed
//! webhooks that report every subscription change.

mod client;
mod event;
mod webhook;

pub use client::{Polar, PolarConfig, PolarError};
pub use event::{Event, SubscriptionEvent};
pub use webhook::{WebhookError, verify};
