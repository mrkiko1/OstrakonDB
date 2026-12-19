//! The one DNS lookup the server makes: a TXT record an appellant placed on their own domain.

use std::time::Duration;

use hickory_resolver::TokioResolver;
use hickory_resolver::proto::rr::{RData, RecordType};

const TIMEOUT: Duration = Duration::from_secs(5);

/// Whether `name` has a TXT record equal to `expected`. Any failure, including a timeout, is no.
pub async fn txt_contains(name: &str, expected: &str) -> bool {
    let lookup = async {
        let resolver = TokioResolver::builder_tokio().ok()?.build().ok()?;
        let answer = resolver.lookup(format!("{name}."), RecordType::TXT).await.ok()?;
        Some(answer.answers().iter().any(|record| match &record.data {
            RData::TXT(txt) => txt.to_string().trim_matches('"') == expected,
            _ => false,
        }))
    };
    tokio::time::timeout(TIMEOUT, lookup).await.ok().flatten().unwrap_or(false)
}
