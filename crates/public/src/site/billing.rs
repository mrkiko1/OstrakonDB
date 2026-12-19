//! Partner through Polar: a checkout link, the customer portal, and the webhook that keeps each
//! account's subscription current. Until Polar is configured, both links answer that payments are
//! not connected, and the webhook refuses everything.

use axum::Json;
use axum::body::Bytes;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use ostrakon_domain::{Interval, Plan};
use ostrakon_polar::Event;
use ostrakon_store::SubscriptionState;
use ostrakon_web::{ApiError, Body, Problem};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

use crate::PublicState;
use crate::session::Session;

const NOT_SET_UP: &str = "Payments are not connected yet. Partner can be granted by hand in the meantime: write to us.";

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct CheckoutRequest {
    pub interval: Interval,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct Link {
    pub url: String,
}

#[utoipa::path(post, path = "/site/checkout", tag = "billing", request_body = CheckoutRequest, responses((status = 200, body = Link), (status = "4XX", body = Problem)))]
pub async fn checkout(
    State(state): State<PublicState>,
    Session(s): Session,
    Body(b): Body<CheckoutRequest>,
) -> Result<Json<Link>, ApiError> {
    let polar = state.polar.as_ref().ok_or(ApiError::Unavailable(NOT_SET_UP))?;
    if state.store.plan_of(s.account_id).await? == Plan::Partner {
        return Err(ApiError::Conflict("You already have Partner.".into()));
    }
    let success = format!("{}/dashboard/plan?checkout=done", state.config.site_origin);
    let url = polar.checkout(s.account_id, &s.email, b.interval, &success).await.map_err(ApiError::internal)?;
    Ok(Json(Link { url }))
}

/// Where to cancel, switch between monthly and yearly, or change the card.
#[utoipa::path(post, path = "/site/portal", tag = "billing", responses((status = 200, body = Link), (status = "4XX", body = Problem)))]
pub async fn portal(State(state): State<PublicState>, Session(s): Session) -> Result<Json<Link>, ApiError> {
    let polar = state.polar.as_ref().ok_or(ApiError::Unavailable(NOT_SET_UP))?;
    if state.store.subscription_of(s.account_id).await?.is_none() {
        return Err(ApiError::NotFound("You have no subscription to manage."));
    }
    Ok(Json(Link { url: polar.portal(s.account_id).await.map_err(ApiError::internal)? }))
}

/// Polar's deliveries. The signature is checked before anything is read, each delivery is handled
/// once, and a failure forgets the delivery so Polar's retry gets another go.
pub async fn webhook(
    State(state): State<PublicState>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<StatusCode, ApiError> {
    let polar = state.polar.as_ref().ok_or(ApiError::Unavailable(NOT_SET_UP))?;
    let header = |name: &str| headers.get(name).and_then(|v| v.to_str().ok()).unwrap_or_default();
    let id = header("webhook-id");
    let now = OffsetDateTime::now_utc().unix_timestamp();
    ostrakon_polar::verify(
        polar.webhook_secret(),
        id,
        header("webhook-timestamp"),
        header("webhook-signature"),
        &body,
        now,
    )
    .map_err(|_| ApiError::Unauthorized("The webhook signature is not valid."))?;
    if !state.store.first_delivery(id).await? {
        return Ok(StatusCode::ACCEPTED);
    }
    let handled = handle(&state, &body).await;
    if let Err(e) = &handled {
        tracing::error!(error = %e, "webhook failed");
        state.store.forget_delivery(id).await?;
    }
    handled.map(|()| StatusCode::ACCEPTED)
}

async fn handle(state: &PublicState, body: &[u8]) -> Result<(), ApiError> {
    match Event::parse(body).map_err(|e| ApiError::BadRequest(format!("The webhook body is not valid: {e}")))? {
        Event::Subscription(s) => {
            let Some(account) = s.account else {
                tracing::warn!(subscription = %s.polar_id, "subscription without an account, ignored");
                return Ok(());
            };
            let applied = state
                .store
                .apply_subscription(&SubscriptionState {
                    polar_id: s.polar_id,
                    account,
                    status: s.status,
                    interval: s.interval,
                    current_period_end: s.current_period_end,
                    cancel_at_period_end: s.cancel_at_period_end,
                    modified_at: s.modified_at,
                })
                .await?;
            tracing::info!(%account, status = %s.status, applied, "subscription updated");
            Ok(())
        }
        Event::Other(kind) => {
            tracing::debug!(%kind, "webhook ignored");
            Ok(())
        }
    }
}
