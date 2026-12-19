//! Daily imports of outside lists. Each list is fetched with a size cap and a timeout, read as one
//! domain per line, filtered, and filed as dormant candidates.

use futures_util::StreamExt;
use ostrakon_domain::{Domain, ImportFilter};
use ostrakon_store::{ImportCount, ImportSource, Store};

/// The largest list accepted; Phishing.Database's full list is about 11 MB.
const MAX_BYTES: usize = 32 * 1024 * 1024;
/// Domains filed per transaction.
const CHUNK: usize = 1000;

#[derive(Debug, thiserror::Error)]
pub enum ImportError {
    #[error("the list could not be fetched: {0}")]
    Fetch(#[from] reqwest::Error),
    #[error("the list answered with status {0}")]
    Status(u16),
    #[error("the list is larger than 32 MB")]
    TooLarge,
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

/// Every enabled source, one after another. A failing source is recorded and the next one runs.
pub async fn run_imports(
    store: &Store,
    http: &reqwest::Client,
) -> Result<Vec<(String, ImportCount)>, Box<dyn std::error::Error + Send + Sync>> {
    let mut done = Vec::new();
    for source in store.import_sources().await? {
        match import(store, http, &source).await {
            Ok(Some((count, etag))) => {
                let total = i32::try_from(count.listed).unwrap_or(i32::MAX);
                store.record_import(&source.id, Ok((total, etag.as_deref()))).await?;
                tracing::info!(source = %source.id, listed = count.listed, new = count.new, verified = count.verified, refused = count.refused, "import done");
                done.push((source.id, count));
            }
            Ok(None) => {
                let renewed = store.renew_listings(&source.id).await?;
                tracing::info!(source = %source.id, renewed, "list unchanged");
            }
            Err(e) => {
                store.record_import(&source.id, Err(&e.to_string())).await?;
                tracing::error!(source = %source.id, error = %e, "import failed");
            }
        }
    }
    Ok(done)
}

/// `None` when the list has not changed since its last `ETag`.
async fn import(
    store: &Store,
    http: &reqwest::Client,
    source: &ImportSource,
) -> Result<Option<(ImportCount, Option<String>)>, ImportError> {
    let mut request = http.get(&source.url);
    if let Some(etag) = &source.etag {
        request = request.header("if-none-match", etag);
    }
    let response = request.send().await?;
    if response.status() == reqwest::StatusCode::NOT_MODIFIED {
        return Ok(None);
    }
    if !response.status().is_success() {
        return Err(ImportError::Status(response.status().as_u16()));
    }
    let etag = response.headers().get("etag").and_then(|v| v.to_str().ok()).map(str::to_owned);
    let mut body = Vec::new();
    let mut stream = response.bytes_stream();
    while let Some(chunk) = stream.next().await {
        body.extend_from_slice(&chunk?);
        if body.len() > MAX_BYTES {
            return Err(ImportError::TooLarge);
        }
    }
    let domains = parse_list(&String::from_utf8_lossy(&body), source.filter);
    let mut total = ImportCount::default();
    for chunk in domains.chunks(CHUNK) {
        let c = store.import_domains(source, chunk).await?;
        total = ImportCount {
            listed: total.listed + c.listed,
            new: total.new + c.new,
            refused: total.refused + c.refused,
            verified: total.verified + c.verified,
        };
    }
    Ok(Some((total, etag)))
}

/// One domain per line. Comments and blank lines are skipped, hosts-file lines (`0.0.0.0 name`) read
/// by their name, anything that is not a registrable domain dropped, and the source's filter applied.
#[must_use]
pub fn parse_list(text: &str, filter: ImportFilter) -> Vec<Domain> {
    let mut domains: Vec<Domain> = text
        .lines()
        .map(|line| line.split('#').next().unwrap_or_default().trim())
        .filter(|line| !line.is_empty())
        .filter_map(|line| line.split_whitespace().last())
        .filter_map(|name| Domain::parse(name).ok())
        .filter(|d| filter.keeps(d.registrable()))
        .collect();
    domains.sort();
    domains.dedup();
    domains
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_plain_and_hosts_lists() {
        let text = "# header\ndlscord-gift.com\n0.0.0.0 steamcornmunity.ru\n\nnot a domain\npaypal-login.com # comment\ndlscord-gift.com\n";
        let kept: Vec<String> = parse_list(text, ImportFilter::DiscordSteam).iter().map(ToString::to_string).collect();
        assert_eq!(kept, ["dlscord-gift.com", "steamcornmunity.ru"]);
        assert_eq!(parse_list(text, ImportFilter::All).len(), 3);
    }
}
