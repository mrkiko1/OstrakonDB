//! Where a short link leads. Only hosts on `SHORTENERS` are ever requested: each redirect is read
//! from its `Location` header and followed only while it stays on a shortener, so the destination a
//! stranger chose is never contacted and no address they control is ever dialled.

use std::time::Duration;

use moka::sync::Cache;
use ostrakon_domain::{SHORTENERS, Url};
use reqwest::header::LOCATION;
use reqwest::redirect::Policy;
use tokio::sync::Semaphore;

/// Shorteners chained longer than this are given up on.
const HOPS: usize = 5;
const TIMEOUT: Duration = Duration::from_secs(3);
/// Requests in flight at once; past this a link is left unresolved.
const CONCURRENT: usize = 32;
const CACHED: u64 = 10_000;
const CACHE_FOR: Duration = Duration::from_secs(3600);

#[derive(Debug)]
pub struct Resolver {
    http: reqwest::Client,
    cache: Cache<String, Option<Url>>,
    slots: Semaphore,
}

impl Resolver {
    pub fn new() -> Result<Self, reqwest::Error> {
        Self::with(reqwest::Client::builder())
    }

    /// With the caller's client settings, as a test needs to stand in for a shortener.
    pub fn with(client: reqwest::ClientBuilder) -> Result<Self, reqwest::Error> {
        let http = client.redirect(Policy::none()).timeout(TIMEOUT).user_agent("OstrakonDB link check").build()?;
        Ok(Self {
            http,
            cache: Cache::builder().max_capacity(CACHED).time_to_live(CACHE_FOR).build(),
            slots: Semaphore::new(CONCURRENT),
        })
    }

    /// The destination of a short link. `None` for any other link, and when it cannot be told.
    pub async fn follow(&self, url: &Url) -> Option<Url> {
        if !url.is_shortened() {
            return None;
        }
        if let Some(known) = self.cache.get(url.original()) {
            return known;
        }
        let _slot = self.slots.try_acquire().ok()?;
        let destination = self.walk(url.original()).await;
        self.cache.insert(url.original().to_owned(), destination.clone());
        destination
    }

    async fn walk(&self, start: &str) -> Option<Url> {
        let mut current = reqwest::Url::parse(start).ok()?;
        let mut moved = false;
        for _ in 0..HOPS {
            if !current.domain().is_some_and(|host| SHORTENERS.contains(&host)) {
                break;
            }
            let response = self.http.head(current.clone()).send().await.ok()?;
            if !response.status().is_redirection() {
                break;
            }
            current = current.join(response.headers().get(LOCATION)?.to_str().ok()?).ok()?;
            moved = true;
        }
        moved.then(|| Url::parse(current.as_str()).ok()).flatten()
    }
}
