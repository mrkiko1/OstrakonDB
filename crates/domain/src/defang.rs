//! Links shown to reviewers are written so no screen, chat or terminal turns them into a link.

/// `https://scam.com/a` becomes `hxxps://scam[.]com/a`: the scheme is broken and every dot of the
/// host is bracketed. Text without a scheme is treated as a host or `host/path`.
#[must_use]
pub fn defang(link: &str) -> String {
    let (scheme, rest) = match link.split_once("://") {
        Some((scheme, rest)) => (Some(scheme), rest),
        None => (None, link),
    };
    let (host, path) = rest.split_at(rest.find('/').unwrap_or(rest.len()));
    let scheme = scheme.map(|s| format!("{}://", s.replacen("tt", "xx", 1).replacen("TT", "XX", 1)));
    format!("{}{}{path}", scheme.unwrap_or_default(), host.replace('.', "[.]"))
}

#[cfg(test)]
mod tests {
    use super::defang;

    #[test]
    fn breaks_scheme_and_host() {
        assert_eq!(defang("https://scam.com/a.b"), "hxxps://scam[.]com/a.b");
        assert_eq!(defang("scam.com/claim"), "scam[.]com/claim");
        assert_eq!(defang("a.b.scam.com"), "a[.]b[.]scam[.]com");
    }
}
