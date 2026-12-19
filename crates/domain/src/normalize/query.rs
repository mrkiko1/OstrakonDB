//! A link's query: most of it is who was sent the link, but on a shared host it can be the page.

/// Parameters that only say where a click came from.
const TRACKING: [&str; 17] = [
    "_ga", "dclid", "fbclid", "gbraid", "gclid", "igshid", "mc_cid", "mc_eid", "msclkid", "ref_src", "si", "ttclid",
    "twclid", "usp", "wbraid", "yclid", "mkt_tok",
];

/// The query without tracking parameters, the rest sorted so one page has one spelling. `None`
/// when nothing is left.
pub(super) fn cleaned(query: Option<&str>) -> Option<String> {
    let mut parts: Vec<&str> = query?.split('&').filter(|p| !p.is_empty() && !is_tracking(p)).collect();
    parts.sort_unstable();
    (!parts.is_empty()).then(|| parts.join("&"))
}

fn is_tracking(part: &str) -> bool {
    let name = part.split('=').next().unwrap_or_default().to_ascii_lowercase();
    name.starts_with("utm_") || TRACKING.contains(&name.as_str())
}
