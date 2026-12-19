//! The console's server: only staff past the second factor get in, only admins change lists, and
//! every image view is recorded.

use std::net::SocketAddr;
use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::extract::ConnectInfo;
use axum::http::{Request, StatusCode, header};
use ostrakon_auth::{Totp, hash_password};
use ostrakon_staff::{StaffConfig, StaffState};
use ostrakon_store::Store;
use ostrakon_vault::{EvidenceDir, Purpose, Vault};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

const ORIGIN: &str = "http://localhost:5174";
const PASSWORD: &str = "correct horse battery";

fn router(pool: PgPool, vault: Arc<Vault>) -> Router {
    let dir = std::env::temp_dir().join(format!("ostrakon-staff-{}", uuid::Uuid::now_v7()));
    std::fs::create_dir_all(&dir).unwrap();
    let state = StaffState::new(
        Store::from_pool(pool),
        EvidenceDir::new(dir, Arc::clone(&vault)),
        vault,
        StaffConfig { console_origin: ORIGIN.into(), trust_proxy: false },
    );
    ostrakon_staff::router(state)
}

async fn call(router: &Router, mut request: Request<Body>) -> (StatusCode, Option<String>, Value) {
    request.extensions_mut().insert(ConnectInfo(SocketAddr::from(([127, 0, 0, 1], 4000))));
    let response = router.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let cookie =
        response.headers().get(header::SET_COOKIE).map(|c| c.to_str().unwrap().split(';').next().unwrap().to_owned());
    let bytes = axum::body::to_bytes(response.into_body(), 1 << 20).await.unwrap();
    (status, cookie, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

fn post(uri: &str, cookie: Option<&str>, body: &Value) -> Request<Body> {
    let mut b = Request::builder()
        .method("POST")
        .uri(uri)
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::ORIGIN, ORIGIN);
    if let Some(c) = cookie {
        b = b.header(header::COOKIE, c);
    }
    b.body(Body::from(body.to_string())).unwrap()
}

fn get(uri: &str, cookie: &str) -> Request<Body> {
    Request::builder().uri(uri).header(header::COOKIE, cookie).body(Body::empty()).unwrap()
}

/// An account with a password, a role (if any) and a confirmed authenticator secret.
async fn person(pool: &PgPool, vault: &Vault, email: &str, role: Option<&str>) -> Totp {
    let hash = hash_password(PASSWORD).unwrap();
    let id: uuid::Uuid = sqlx::query_scalar("insert into accounts (email, password_hash) values ($1, $2) returning id")
        .bind(email)
        .bind(hash)
        .fetch_one(pool)
        .await
        .unwrap();
    if let Some(role) = role {
        sqlx::query("insert into staff (account_id, role) values ($1, $2::staff_role)")
            .bind(id)
            .bind(role)
            .execute(pool)
            .await
            .unwrap();
    }
    let totp = Totp::generate().unwrap();
    let sealed = vault.seal(Purpose::Totp, totp.bytes()).unwrap();
    sqlx::query("insert into totp_secrets (account_id, sealed_secret, confirmed_at) values ($1, $2, now())")
        .bind(id)
        .bind(sealed)
        .execute(pool)
        .await
        .unwrap();
    totp
}

async fn sign_in(router: &Router, email: &str, totp: &Totp) -> String {
    let (status, cookie, _) =
        call(router, post("/staff/login", None, &json!({ "email": email, "password": PASSWORD }))).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let cookie = cookie.unwrap();
    let code = totp.code(time::OffsetDateTime::now_utc().unix_timestamp().unsigned_abs());
    let (status, _, body) = call(router, post("/staff/totp", Some(&cookie), &json!({ "code": code }))).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    cookie
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn only_staff_past_the_second_factor_get_in(pool: PgPool) {
    let vault = Arc::new(Vault::new(&[5; 32]));
    let router = router(pool.clone(), Arc::clone(&vault));
    let outsider = person(&pool, &vault, "user@example.com", None).await;
    let (status, _, _) =
        call(&router, post("/staff/login", None, &json!({ "email": "user@example.com", "password": PASSWORD }))).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "an account that is not staff cannot sign in");
    drop(outsider);

    let totp = person(&pool, &vault, "rev@example.com", Some("reviewer")).await;
    let (_, cookie, _) =
        call(&router, post("/staff/login", None, &json!({ "email": "rev@example.com", "password": PASSWORD }))).await;
    let cookie = cookie.unwrap();
    assert_eq!(
        call(&router, get("/staff/queue", &cookie)).await.0,
        StatusCode::UNAUTHORIZED,
        "the password alone is not enough"
    );
    let (status, _, _) = call(&router, post("/staff/totp", Some(&cookie), &json!({ "code": "000000" }))).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let code = totp.code(time::OffsetDateTime::now_utc().unix_timestamp().unsigned_abs());
    assert_eq!(
        call(&router, post("/staff/totp", Some(&cookie), &json!({ "code": code }))).await.0,
        StatusCode::NO_CONTENT
    );
    assert_eq!(call(&router, get("/staff/queue", &cookie)).await.0, StatusCode::OK);
    let (_, other, _) =
        call(&router, post("/staff/login", None, &json!({ "email": "rev@example.com", "password": PASSWORD }))).await;
    let replay = call(&router, post("/staff/totp", Some(&other.unwrap()), &json!({ "code": code }))).await;
    assert_eq!(replay.0, StatusCode::UNAUTHORIZED, "a code works once");
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn reviewers_review_and_only_admins_change_lists(pool: PgPool) {
    let vault = Arc::new(Vault::new(&[5; 32]));
    let router = router(pool.clone(), Arc::clone(&vault));
    let reviewer =
        sign_in(&router, "rev@example.com", &person(&pool, &vault, "rev@example.com", Some("reviewer")).await).await;
    let admin =
        sign_in(&router, "admin@example.com", &person(&pool, &vault, "admin@example.com", Some("admin")).await).await;
    let host = json!({ "host": "scam-host.xyz", "reason": "test" });
    assert_eq!(call(&router, post("/staff/hosts/never", Some(&reviewer), &host)).await.0, StatusCode::FORBIDDEN);
    assert_eq!(call(&router, post("/staff/hosts/never", Some(&admin), &host)).await.0, StatusCode::NO_CONTENT);
    let evil = Request::builder()
        .method("POST")
        .uri("/staff/hosts/shared")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::ORIGIN, "https://evil.example")
        .header(header::COOKIE, &admin)
        .body(Body::from(host.to_string()))
        .unwrap();
    assert_eq!(call(&router, evil).await.0, StatusCode::FORBIDDEN, "only the console's origin");
    let audit: Vec<String> =
        sqlx::query_scalar("select action from audit_log order by id").fetch_all(&pool).await.unwrap();
    assert!(audit.contains(&"never_list.add".to_owned()));
}
