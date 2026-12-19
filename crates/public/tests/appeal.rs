//! An appeal from the site's form to an upheld decision: the entry is revoked and no longer found.

mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use common::{api_key, call, get, signed_in, state};
use ostrakon_domain::{AppealStatus, Category, Domain, Subject};
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn an_upheld_appeal_revokes_the_entry(pool: PgPool) {
    let s = state(pool.clone(), false);
    let router = ostrakon_public::router(s.clone());
    let key = api_key(&router, &signed_in(&router, &pool, "a@example.com").await).await;
    let entry = s
        .store
        .insert_candidate(&Subject::Domain(Domain::parse("mine.xyz").unwrap()), Category::Crypto)
        .await
        .unwrap()
        .id;
    sqlx::query("update entries set status = 'confirmed'").execute(&pool).await.unwrap();

    let boundary = "x-ostrakon-test";
    let form = format!(
        "--{boundary}\r\nContent-Disposition: form-data; name=\"entry_id\"\r\n\r\n{entry}\r\n--{boundary}\r\nContent-Disposition: form-data; name=\"reason\"\r\n\r\nThis is my shop.\r\n--{boundary}--\r\n"
    );
    let filed = Request::builder()
        .method("POST")
        .uri("/site/appeals")
        .header(header::CONTENT_TYPE, format!("multipart/form-data; boundary={boundary}"))
        .header(header::ORIGIN, common::ORIGIN)
        .body(Body::from(form))
        .unwrap();
    let filed = call(&router, filed).await;
    assert_eq!(filed.status, StatusCode::OK, "{:?}", filed.body);
    assert_eq!(filed.body["appeal"]["dns"]["name"], "_ostrakon.mine.xyz");
    let secret = filed.body["secret"].as_str().unwrap().to_owned();

    let staff: uuid::Uuid = sqlx::query_scalar("select id from accounts").fetch_one(&pool).await.unwrap();
    let appeal = s.store.appeal_by_secret(&ostrakon_auth::Secret::hash_of(&secret)).await.unwrap().unwrap();
    s.store.decide_appeal(appeal.id, staff, true, "It was wrong.").await.unwrap();

    let status =
        call(&router, common::send(common::json("POST", "/site/appeals/status"), &json!({ "secret": secret }))).await;
    assert_eq!(status.body["status"], json!(AppealStatus::Upheld));
    assert_eq!(status.body["reply"], "It was wrong.");
    let lookup = call(&router, get("/v1/domains/mine.xyz", Some(&key))).await;
    assert_eq!(lookup.body["entry"], serde_json::Value::Null);
}
