#![allow(dead_code, reason = "each test file uses a different part")]

use std::net::SocketAddr;
use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::extract::ConnectInfo;
use axum::http::{HeaderMap, Request, StatusCode, header};
use ostrakon_feed::FeedSigner;
use ostrakon_index::Matcher;
use ostrakon_mail::Mailer;
use ostrakon_polar::{Polar, PolarConfig};
use ostrakon_public::{Limits, PublicConfig, PublicState};
use ostrakon_resolve::Resolver;
use ostrakon_store::Store;
use ostrakon_vault::{EvidenceDir, Vault};
use serde_json::Value;
use sqlx::PgPool;
use tower::ServiceExt;

pub const ORIGIN: &str = "http://localhost:5173";
pub const WEBHOOK_SECRET: &str = "polar_whs_test";
pub const FEED_SEED: [u8; 32] = [9; 32];

pub fn state(pool: PgPool, with_polar: bool) -> PublicState {
    let dir = std::env::temp_dir().join(format!("ostrakon-http-{}", uuid::Uuid::now_v7()));
    std::fs::create_dir_all(&dir).unwrap();
    let polar = with_polar.then(|| {
        Polar::new(PolarConfig {
            api: "http://127.0.0.1:9".into(),
            token: "t".into(),
            monthly_product: "m".into(),
            yearly_product: "y".into(),
            webhook_secret: WEBHOOK_SECRET.into(),
        })
        .unwrap()
    });
    PublicState {
        store: Store::from_pool(pool),
        index: Arc::new(Matcher::create(dir.join("live.ostidx"), &ostrakon_index::build(Vec::new(), 0)).unwrap()),
        resolver: Arc::new(Resolver::new().unwrap()),
        evidence: EvidenceDir::new(dir.clone(), Arc::new(Vault::new(&[3; 32]))),
        signer: Arc::new(FeedSigner::new(&FEED_SEED)),
        mailer: Mailer::Folder(dir.join("mail")),
        polar,
        discord: None,
        config: Arc::new(PublicConfig { site_origin: ORIGIN.into(), snapshot_dir: dir, trust_proxy: false }),
        limits: Arc::new(Limits::default()),
        feed: tokio::sync::broadcast::channel(8).0,
        shutdown: tokio_util::sync::CancellationToken::new(),
    }
}

pub struct Reply {
    pub status: StatusCode,
    pub headers: HeaderMap,
    pub body: Value,
}

/// Sends a request as if from 127.0.0.1, the way the server's listener would.
pub async fn call(router: &Router, mut request: Request<Body>) -> Reply {
    request.extensions_mut().insert(ConnectInfo(SocketAddr::from(([127, 0, 0, 1], 4000))));
    let response = router.clone().oneshot(request).await.unwrap();
    let (status, headers) = (response.status(), response.headers().clone());
    let bytes = axum::body::to_bytes(response.into_body(), 1 << 20).await.unwrap();
    Reply { status, headers, body: serde_json::from_slice(&bytes).unwrap_or(Value::Null) }
}

/// A JSON request from the site's own origin.
pub fn json(method: &str, uri: &str) -> axum::http::request::Builder {
    Request::builder()
        .method(method)
        .uri(uri)
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::ORIGIN, ORIGIN)
}

pub fn send(builder: axum::http::request::Builder, body: &Value) -> Request<Body> {
    builder.body(Body::from(body.to_string())).unwrap()
}

/// Registers and confirms an account through the routes and returns its session cookie.
pub async fn signed_in(router: &Router, pool: &PgPool, email: &str) -> String {
    let body = serde_json::json!({ "email": email, "password": "correct horse battery" });
    let reply = call(router, send(json("POST", "/site/register"), &body)).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{:?}", reply.body);
    let cookie = reply.headers[header::SET_COOKIE].to_str().unwrap().split(';').next().unwrap().to_owned();
    sqlx::query("update accounts set email_confirmed_at = now() where email = $1")
        .bind(email)
        .execute(pool)
        .await
        .unwrap();
    cookie
}

/// Makes a key through the site and returns it.
pub async fn api_key(router: &Router, cookie: &str) -> String {
    let body = serde_json::json!({ "name": "bot" });
    let reply = call(router, send(json("POST", "/site/keys").header(header::COOKIE, cookie), &body)).await;
    assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
    reply.body["key"].as_str().unwrap().to_owned()
}

pub fn get(uri: &str, key: Option<&str>) -> Request<Body> {
    let mut builder = Request::builder().uri(uri);
    if let Some(key) = key {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {key}"));
    }
    builder.body(Body::empty()).unwrap()
}
