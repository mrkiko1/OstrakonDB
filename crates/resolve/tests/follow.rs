//! A local server stands in for the shorteners; every other name must never be asked for.

use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use axum::Router;
use axum::extract::State;
use axum::http::{StatusCode, Uri, header};
use ostrakon_domain::{SHORTENERS, Url};
use ostrakon_resolve::Resolver;

async fn shortener(State(hits): State<Arc<AtomicUsize>>, uri: Uri) -> (StatusCode, [(header::HeaderName, String); 1]) {
    hits.fetch_add(1, Ordering::SeqCst);
    let port = uri.path().rsplit('/').next().unwrap_or_default().to_owned();
    let to = if uri.path().starts_with("/chain/") {
        format!("http://t.co:{port}/end/{port}")
    } else if uri.path().starts_with("/loop/") {
        uri.path().to_owned()
    } else if uri.path().starts_with("/end/") {
        "https://scam.xyz/claim?u=1".to_owned()
    } else {
        return (StatusCode::OK, [(header::LOCATION, String::new())]);
    };
    (StatusCode::MOVED_PERMANENTLY, [(header::LOCATION, to)])
}

async fn stand_in() -> (Resolver, u16, Arc<AtomicUsize>) {
    let hits = Arc::new(AtomicUsize::new(0));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let app = Router::new().fallback(shortener).with_state(Arc::clone(&hits));
    tokio::spawn(async move { axum::serve(listener, app).await });
    let client = SHORTENERS
        .iter()
        .fold(reqwest::Client::builder().no_proxy(), |c, host| c.resolve(host, SocketAddr::from(([127, 0, 0, 1], 0))));
    (Resolver::with(client).unwrap(), addr.port(), hits)
}

#[tokio::test]
async fn follows_a_chain_and_never_visits_the_destination() {
    let (resolver, port, hits) = stand_in().await;
    let url = Url::parse(&format!("http://bit.ly:{port}/chain/{port}")).unwrap();
    let end = resolver.follow(&url).await.unwrap();
    assert_eq!(end.as_str(), "scam.xyz/claim");
    assert_eq!(hits.load(Ordering::SeqCst), 2);
    resolver.follow(&url).await.unwrap();
    assert_eq!(hits.load(Ordering::SeqCst), 2, "the answer is cached");
}

#[tokio::test]
async fn gives_up_on_loops_and_leaves_other_links_alone() {
    let (resolver, port, hits) = stand_in().await;
    let looping = Url::parse(&format!("http://bit.ly:{port}/loop/{port}")).unwrap();
    assert_eq!(resolver.follow(&looping).await.map(|u| u.to_string()), Some(format!("bit.ly:{port}/loop/{port}")));
    assert_eq!(hits.load(Ordering::SeqCst), 5);
    let ordinary = Url::parse(&format!("http://scam.xyz:{port}/a")).unwrap();
    assert!(resolver.follow(&ordinary).await.is_none());
    assert_eq!(hits.load(Ordering::SeqCst), 5);
}
