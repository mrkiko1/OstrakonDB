//! Answering a lookup from the compiled index: nothing here asks the database.

use ostrakon_domain::{DHash, Domain, MAX_NEAR_BITS, NEAR_BITS, Sha256, Url, lookalike};
use ostrakon_index::Matcher;

use crate::PublicState;
use crate::dto::{EntryOut, Lookup, NearOut};

/// The listing of a domain or of a parent of it.
pub fn domain(index: &Matcher, domain: &Domain) -> Lookup {
    let entry = index.find_domain(domain).map(|(record, name)| EntryOut::named(&record, name));
    Lookup { lookalike_of: lookalike(domain), ..Lookup::of(entry) }
}

/// The listing of a link, or else of its host: a listed domain covers every link on it.
pub fn url(index: &Matcher, url: &Url) -> Lookup {
    match index.find_url(url) {
        Some((record, value)) => {
            Lookup { lookalike_of: lookalike(url.host()), ..Lookup::of(Some(EntryOut::named(&record, &value))) }
        }
        None => domain(index, url.host()),
    }
}

/// `url`, and for a short link that is not listed itself, where it leads.
pub async fn url_following(state: &PublicState, link: &Url) -> Lookup {
    let here = url(&state.index, link);
    if here.entry.is_some() {
        return here;
    }
    match state.resolver.follow(link).await {
        Some(there) => Lookup { resolved: Some(there.to_string()), ..url(&state.index, &there) },
        None => here,
    }
}

/// An exact match by file hash and near matches by dHash. The error is a reason to show.
pub fn image(
    index: &Matcher,
    sha256: Option<&str>,
    dhash: Option<&str>,
    max_distance: Option<u32>,
) -> Result<Lookup, String> {
    if sha256.is_none() && dhash.is_none() {
        return Err("Send sha256, dhash or both.".into());
    }
    let sha256 = sha256.map(str::parse::<Sha256>).transpose().map_err(|_| "sha256 must be 64 hex digits.")?;
    let dhash = dhash.map(str::parse::<DHash>).transpose().map_err(|_| "dhash must be 16 hex digits.")?;
    let max = max_distance.unwrap_or(NEAR_BITS);
    if max > MAX_NEAR_BITS {
        return Err(format!("max_distance can be 0 to {MAX_NEAR_BITS}."));
    }
    let entry = sha256.and_then(|s| index.find_image(s)).map(|record| EntryOut::unnamed(&record));
    let near = dhash.map_or_else(Vec::new, |d| {
        let exact = entry.as_ref().map(|e| e.id);
        index.near(d, max).iter().map(NearOut::from).filter(|n| Some(n.entry.id) != exact).collect()
    });
    Ok(Lookup { near, ..Lookup::of(entry) })
}
