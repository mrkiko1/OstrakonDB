//! Partner end to end: a signed Polar delivery raises the limits, a cancellation lowers them, and
//! forged, stale or repeated deliveries change nothing.

mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use common::{WEBHOOK_SECRET, api_key, call, get, json, send, signed_in, state};
use hmac::{Hmac, KeyInit, Mac};
use serde_json::{Value, json as body};
use sqlx::PgPool;

fn delivery(id: &str, timestamp: i64, payload: &Value, secret: &str) -> Request<Body> {
    let bytes = payload.to_string();
    let mut mac = Hmac::<sha2::Sha256>::new_from_slice(secret.as_bytes()).unwrap();
    mac.update(format!("{id}.{timestamp}.{bytes}").as_bytes());
    let signature = format!("v1,{}", data_encoding::BASE64.encode(&mac.finalize().into_bytes()));
    Request::builder()
        .method("POST")
        .uri("/polar/webhook")
        .header(header::CONTENT_TYPE, "application/json")
        .header("webhook-id", id)
        .header("webhook-timestamp", timestamp.to_string())
        .header("webhook-signature", signature)
        .body(Body::from(bytes))
        .unwrap()
}

fn subscription(account: &str, status: &str, modified: &str) -> Value {
    body!({
        "type": "subscription.updated",
        "data": {
            "id": "sub_1", "status": status, "recurring_interval": "month", "cancel_at_period_end": false,
            "current_period_end": "2027-01-19T00:00:00Z", "created_at": "2026-12-19T00:00:00Z", "modified_at": modified,
            "customer": { "external_id": account }, "metadata": {}
        }
    })
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn a_purchase_raises_the_limits_and_cancelling_lowers_them(pool: PgPool) {
    let router = ostrakon_public::router(state(pool.clone(), true));
    let cookie = signed_in(&router, &pool, "a@example.com").await;
    let key = api_key(&router, &cookie).await;
    let account: uuid::Uuid = sqlx::query_scalar("select id from accounts").fetch_one(&pool).await.unwrap();
    let now = time::OffsetDateTime::now_utc().unix_timestamp();
    let plan = || async {
        let me = call(
            &router,
            Request::builder().uri("/site/me").header(header::COOKIE, &cookie).body(Body::empty()).unwrap(),
        )
        .await;
        me.body["plan"].as_str().unwrap().to_owned()
    };

    let active = subscription(&account.to_string(), "active", "2026-12-19T10:00:00Z");
    assert_eq!(call(&router, delivery("msg_1", now, &active, "wrong secret")).await.status, StatusCode::UNAUTHORIZED);
    assert_eq!(
        call(&router, delivery("msg_1", now - 600, &active, WEBHOOK_SECRET)).await.status,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(plan().await, "free");

    assert_eq!(call(&router, delivery("msg_1", now, &active, WEBHOOK_SECRET)).await.status, StatusCode::ACCEPTED);
    assert_eq!(plan().await, "partner");
    let lookup = call(&router, get("/v1/domains/a.xyz", Some(&key))).await;
    assert_eq!(lookup.headers["ostrakon-remaining-month"], "9999999", "Partner's month");

    // the same delivery again, and an older state arriving late, change nothing
    let older = subscription(&account.to_string(), "canceled", "2026-12-19T09:00:00Z");
    assert_eq!(call(&router, delivery("msg_1", now, &older, WEBHOOK_SECRET)).await.status, StatusCode::ACCEPTED);
    assert_eq!(call(&router, delivery("msg_2", now, &older, WEBHOOK_SECRET)).await.status, StatusCode::ACCEPTED);
    assert_eq!(plan().await, "partner");

    let ended = subscription(&account.to_string(), "canceled", "2026-12-20T10:00:00Z");
    assert_eq!(call(&router, delivery("msg_3", now, &ended, WEBHOOK_SECRET)).await.status, StatusCode::ACCEPTED);
    assert_eq!(plan().await, "free");
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn without_polar_checkout_says_payments_are_not_connected(pool: PgPool) {
    let router = ostrakon_public::router(state(pool.clone(), false));
    let cookie = signed_in(&router, &pool, "a@example.com").await;
    let interval = body!({ "interval": "month" });
    let reply = call(&router, send(json("POST", "/site/checkout").header(header::COOKIE, &cookie), &interval)).await;
    assert_eq!(reply.status, StatusCode::SERVICE_UNAVAILABLE);
    assert!(reply.body["detail"].as_str().unwrap().starts_with("Payments are not connected yet"));
}
