//! The site's cookie routes: one account never reaches another's, and only the site's own origin
//! may change anything.

mod common;

use axum::http::{StatusCode, header};
use common::{api_key, call, get, json, send, signed_in, state};
use serde_json::json as body;
use sqlx::PgPool;

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn another_origin_cannot_change_anything(pool: PgPool) {
    let router = ostrakon_public::router(state(pool.clone(), false));
    let cookie = signed_in(&router, &pool, "a@example.com").await;
    let new_key = body!({ "name": "bot" });
    for origin in [Some("https://evil.example"), None] {
        let mut builder = axum::http::Request::builder()
            .method("POST")
            .uri("/site/keys")
            .header(header::CONTENT_TYPE, "application/json")
            .header(header::COOKIE, &cookie);
        if let Some(origin) = origin {
            builder = builder.header(header::ORIGIN, origin);
        }
        assert_eq!(call(&router, send(builder, &new_key)).await.status, StatusCode::FORBIDDEN, "{origin:?}");
    }
    let keys: i64 = sqlx::query_scalar("select count(*) from api_keys").fetch_one(&pool).await.unwrap();
    assert_eq!(keys, 0);
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn one_account_cannot_touch_anothers_keys(pool: PgPool) {
    let router = ostrakon_public::router(state(pool.clone(), false));
    let alice = signed_in(&router, &pool, "alice@example.com").await;
    let mallory = signed_in(&router, &pool, "mallory@example.com").await;
    api_key(&router, &alice).await;
    let id: uuid::Uuid = sqlx::query_scalar("select id from api_keys").fetch_one(&pool).await.unwrap();
    let revoke = json("DELETE", &format!("/site/keys/{id}"))
        .header(header::COOKIE, &mallory)
        .body(axum::body::Body::empty())
        .unwrap();
    assert_eq!(call(&router, revoke).await.status, StatusCode::NOT_FOUND);
    let listed = call(
        &router,
        axum::http::Request::builder()
            .uri("/site/keys")
            .header(header::COOKIE, &mallory)
            .body(axum::body::Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(listed.body, body!([]));
    let live: i64 =
        sqlx::query_scalar("select count(*) from api_keys where revoked_at is null").fetch_one(&pool).await.unwrap();
    assert_eq!(live, 1);
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn a_wrong_password_and_an_unknown_address_answer_alike(pool: PgPool) {
    let router = ostrakon_public::router(state(pool.clone(), false));
    signed_in(&router, &pool, "a@example.com").await;
    let wrong = body!({ "email": "a@example.com", "password": "not the password at all" });
    let unknown = body!({ "email": "nobody@example.com", "password": "not the password at all" });
    let a = call(&router, send(json("POST", "/site/login"), &wrong)).await;
    let b = call(&router, send(json("POST", "/site/login"), &unknown)).await;
    assert_eq!((a.status, &a.body["detail"]), (b.status, &b.body["detail"]));
    assert_eq!(a.status, StatusCode::UNAUTHORIZED);
    let me = call(&router, get("/site/me", None)).await;
    assert_eq!(me.status, StatusCode::UNAUTHORIZED);
}
