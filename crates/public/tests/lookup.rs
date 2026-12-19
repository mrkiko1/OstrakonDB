//! What lookups answer, from the compiled index alone.

mod common;

use axum::Router;
use axum::http::{StatusCode, header};
use common::{api_key, call, json, send, signed_in, state};
use ostrakon_domain::{Category, DHash, Domain, ImageHashes, Sha256, Status, Subject, Url};
use ostrakon_public::PublicState;
use serde_json::{Value, json as body};
use sqlx::PgPool;

fn domain(s: &str) -> Subject {
    Subject::Domain(Domain::parse(s).unwrap())
}

fn link(s: &str) -> Subject {
    Subject::Url(Url::parse(s).unwrap())
}

fn image(name: &str, dhash: u64) -> Subject {
    Subject::Image(ImageHashes { sha256: Sha256::of(name.as_bytes()), dhash: Some(DHash(dhash)) })
}

async fn put(s: &PublicState, pool: &PgPool, subject: &Subject, status: Status) {
    let id = s.store.insert_candidate(subject, Category::Crypto).await.unwrap().id;
    sqlx::query("update entries set status = $1 where id = $2").bind(status).bind(id).execute(pool).await.unwrap();
}

async fn ready(pool: &PgPool) -> (PublicState, Router, String) {
    let s = state(pool.clone(), false);
    let router = ostrakon_public::router(s.clone());
    let key = api_key(&router, &signed_in(&router, pool, "a@example.com").await).await;
    (s, router, key)
}

async fn ask(router: &Router, key: &str, items: Value) -> Vec<Value> {
    let request = json("POST", "/v1/lookup").header(header::AUTHORIZATION, format!("Bearer {key}"));
    let reply = call(router, send(request, &body!({ "items": items }))).await;
    assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
    reply.body["results"].as_array().unwrap().clone()
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn only_published_entries_are_ever_found(pool: PgPool) {
    let (s, router, key) = ready(&pool).await;
    let hidden = [Status::Candidate, Status::Rejected, Status::Revoked, Status::Expired];
    let mut items = Vec::new();
    for (i, status) in hidden.into_iter().enumerate() {
        let name = format!("hidden{i}.com");
        put(&s, &pool, &domain(&name), status).await;
        put(&s, &pool, &link(&format!("https://{name}/x")), status).await;
        put(&s, &pool, &image(&name, 0xff), status).await;
        items.push(body!({ "type": "domain", "value": name }));
        items.push(body!({ "type": "url", "value": format!("http://{name}/x") }));
        items.push(
            body!({ "type": "image", "sha256": Sha256::of(name.as_bytes()).to_string(), "dhash": "00000000000000ff" }),
        );
    }
    s.refresh_index().await.unwrap();
    for answer in ask(&router, &key, Value::Array(items)).await {
        assert_eq!((&answer["entry"], &answer["near"]), (&Value::Null, &Value::Null), "{answer}");
    }
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn the_most_specific_listing_wins_and_private_suffixes_stay_apart(pool: PgPool) {
    let (s, router, key) = ready(&pool).await;
    for name in ["scam.com", "a.scam.com", "scam.github.io"] {
        put(&s, &pool, &domain(name), Status::Confirmed).await;
    }
    put(&s, &pool, &link("https://files.com/gift?ref=1"), Status::Verified).await;
    s.refresh_index().await.unwrap();
    let items = [
        "login.scam.com",
        "x.y.a.scam.com",
        "scam.com.evil.net",
        "notscam.com",
        "www.scam.github.io",
        "honest.github.io",
    ]
    .map(|v| body!({ "type": "domain", "value": v }));
    let found: Vec<Value> =
        ask(&router, &key, Value::Array(items.to_vec())).await.iter().map(|a| a["entry"]["value"].clone()).collect();
    assert_eq!(
        found,
        [body!("scam.com"), body!("a.scam.com"), Value::Null, Value::Null, body!("scam.github.io"), Value::Null]
    );
    let links = body!([
        { "type": "url", "value": "http://Files.com/gift#x" },
        { "type": "url", "value": "https://files.com/gift/" },
        { "type": "domain", "value": "files.com" },
        { "type": "domain", "value": "dlscord.com" },
    ]);
    let answers = ask(&router, &key, links).await;
    assert_eq!(answers[0]["entry"]["value"], "files.com/gift");
    assert_eq!((&answers[1]["entry"], &answers[2]["entry"]), (&Value::Null, &Value::Null));
    assert_eq!(answers[3]["lookalike_of"], "discord");
}

#[sqlx::test(migrator = "ostrakon_store::MIGRATOR")]
async fn the_caller_chooses_how_near_is_near(pool: PgPool) {
    let (s, router, key) = ready(&pool).await;
    put(&s, &pool, &image("a.png", 0b11_1111), Status::Confirmed).await;
    s.refresh_index().await.unwrap();
    let at = |max: Option<u32>| body!({ "type": "image", "dhash": "0000000000000000", "max_distance": max });
    let answers = ask(&router, &key, body!([at(None), at(Some(5)), at(Some(6)), at(Some(11))])).await;
    assert_eq!((&answers[0]["near"], &answers[1]["near"]), (&Value::Null, &Value::Null));
    assert_eq!(answers[2]["near"][0]["distance"], 6);
    assert!(answers[3]["error"].as_str().unwrap().contains("0 to 10"));
}
