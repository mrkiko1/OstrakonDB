//! Published entries as records of the compiled index.

use ostrakon_domain::EntryKind;
use ostrakon_index::{Record, build, domain_key, url_key};
use ostrakon_store::{Entry, Store};

/// `None` for a row that lacks what its kind is filed under.
#[must_use]
pub fn record(entry: &Entry) -> Option<Record> {
    let key = match entry.kind {
        EntryKind::Domain => domain_key(entry.value.as_deref()?),
        EntryKind::Url => url_key(entry.value.as_deref()?),
        EntryKind::Image => entry.sha256?.0,
    };
    Some(Record {
        key,
        id: entry.id.into_bytes(),
        dhash: entry.dhash,
        first_seen: entry.first_seen.date(),
        last_seen: entry.last_seen.date(),
        expires: (entry.last_seen + entry.kind.lifetime()).date(),
        kind: entry.kind,
        category: entry.category,
        tier: entry.status,
    })
}

/// The index of everything published right now.
pub async fn current_index(store: &Store) -> Result<Vec<u8>, ostrakon_store::Error> {
    let mut records = Vec::new();
    let (seq, _) = store
        .snapshot(|entry| {
            records.extend(record(entry));
            Ok(())
        })
        .await?;
    Ok(build(records, seq.unsigned_abs()))
}
