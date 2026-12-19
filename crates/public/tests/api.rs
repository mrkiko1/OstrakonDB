//! The keyed API: who may call it, what it shows, and its limits.

mod common;

use axum::body::Body;
use axum::http::Request;
use axum::http::{StatusCode, header};
use common::{api_key, call, get, json, send, signed_in, state};
use ostrakon_domain::{Category, Domain, Subject};
use serde_json::json as body;
use sqlx::PgPool;

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn no_key_or_a_bad_key_is_refused_with_a_problem(pool: PgPool) {
    let router = ostrakon_public::router(state(pool, false));
    for key in [None, Some("not-a-key"), Some("ost_live_0000000000000000000000000000000000000000000")] {
        let reply = call(&router, get("/v1/domains/scam.xyz", key)).await;
        assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
        assert_eq!(reply.headers[header::CONTENT_TYPE], "application/problem+json");
        assert!(reply.body["detail"].as_str().unwrap().len() > 10);
    }
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn candidates_never_leave_and_listings_cover_subdomains(pool: PgPool) {
    let s = state(pool.clone(), false);
    let router = ostrakon_public::router(s.clone());
    let key = api_key(&router, &signed_in(&router, &pool, "a@example.com").await).await;
    let id = s
        .store
        .insert_candidate(&Subject::Domain(Domain::parse("scam.xyz").unwrap()), Category::Crypto)
        .await
        .unwrap()
        .id;
    s.refresh_index().await.unwrap();
    let reply = call(&router, get("/v1/domains/login.scam.xyz", Some(&key))).await;
    assert_eq!((reply.status, &reply.body["entry"]), (StatusCode::OK, &serde_json::Value::Null));
    let search = call(&router, send(json("POST", "/site/search"), &body!({ "q": "scam.xyz" }))).await;
    assert_eq!(search.body["entry"], serde_json::Value::Null, "the site search hides candidates too");

    sqlx::query("update entries set status = 'confirmed' where id = $1").bind(id).execute(&pool).await.unwrap();
    s.refresh_index().await.unwrap();
    let reply = call(&router, get("/v1/domains/login.scam.xyz", Some(&key))).await;
    assert_eq!(reply.body["entry"]["value"], "scam.xyz");
    assert_eq!(reply.body["entry"]["tier"], "confirmed");
    assert_eq!(reply.headers["ostrakon-remaining-month"], "299998");

    // an app sends no Origin: the check for cookie routes must not reach the keyed API
    let request = Request::post("/v1/urls/lookup")
        .header(header::AUTHORIZATION, format!("Bearer {key}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body!({ "url": "https://www.scam.xyz/gift" }).to_string()))
        .unwrap();
    let reply = call(&router, request).await;
    assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
    assert_eq!(reply.body["entry"]["value"], "scam.xyz", "a listed domain covers its links");
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn the_month_limit_counts_batch_items(pool: PgPool) {
    let router = ostrakon_public::router(state(pool.clone(), false));
    let key = api_key(&router, &signed_in(&router, &pool, "a@example.com").await).await;
    sqlx::query("insert into usage_daily (account_id, day, lookups) select id, current_date, 299999 from accounts")
        .execute(&pool)
        .await
        .unwrap();
    let batch = body!({ "items": [{ "type": "domain", "value": "a.xyz" }, { "type": "domain", "value": "b.xyz" }] });
    let request = send(json("POST", "/v1/lookup").header(header::AUTHORIZATION, format!("Bearer {key}")), &batch);
    let reply = call(&router, request).await;
    assert_eq!(reply.status, StatusCode::TOO_MANY_REQUESTS);
    assert!(reply.headers.contains_key(header::RETRY_AFTER));
    let one = call(&router, get("/v1/domains/a.xyz", Some(&key))).await;
    assert_eq!((one.status, &one.headers["ostrakon-remaining-month"]), (StatusCode::OK, &"0".parse().unwrap()));
    let too_big = body!({ "items": vec![body!({ "type": "domain", "value": "a.xyz" }); 51] });
    let request = send(json("POST", "/v1/lookup").header(header::AUTHORIZATION, format!("Bearer {key}")), &too_big);
    assert_eq!(call(&router, request).await.status, StatusCode::BAD_REQUEST, "Free batches hold up to 50");
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn submitting_needs_an_approved_key(pool: PgPool) {
    let router = ostrakon_public::router(state(pool.clone(), false));
    let key = api_key(&router, &signed_in(&router, &pool, "a@example.com").await).await;
    let sub = body!({ "type": "domain", "value": "scam.xyz", "category": "crypto" });
    let request = || send(json("POST", "/v1/submissions").header(header::AUTHORIZATION, format!("Bearer {key}")), &sub);
    assert_eq!(call(&router, request()).await.status, StatusCode::FORBIDDEN);
    sqlx::query("update api_keys set submit_approved_at = now()").execute(&pool).await.unwrap();
    let reply = call(&router, request()).await;
    assert_eq!((reply.status, &reply.body["status"]), (StatusCode::OK, &body!("candidate")));
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn feed_responses_are_signed_and_the_stream_is_for_partner(pool: PgPool) {
    let router = ostrakon_public::router(state(pool.clone(), false));
    let key = api_key(&router, &signed_in(&router, &pool, "a@example.com").await).await;
    let request = get("/v1/feed/changes?after=0", Some(&key));
    let mut req = request;
    req.extensions_mut().insert(axum::extract::ConnectInfo(std::net::SocketAddr::from(([127, 0, 0, 1], 1))));
    let response = tower::ServiceExt::oneshot(router.clone(), req).await.unwrap();
    let header = response.headers()["ostrakon-signature"].to_str().unwrap().to_owned();
    let bytes = axum::body::to_bytes(response.into_body(), 1 << 20).await.unwrap();
    let public = *ed25519_dalek::SigningKey::from_bytes(&common::FEED_SEED).verifying_key().as_bytes();
    let now = time::OffsetDateTime::now_utc().unix_timestamp();
    ostrakon_feed::verify(&public, &header, &bytes, now).unwrap();
    assert!(ostrakon_feed::verify(&public, &header, b"{}", now).is_err());

    let stream = call(&router, get("/v1/feed/stream", Some(&key))).await;
    assert_eq!(stream.status, StatusCode::FORBIDDEN);
}
