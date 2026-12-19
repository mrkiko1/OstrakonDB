use ostrakon_domain::{Domain, ParseError};

fn ok(input: &str) -> String {
    Domain::parse(input).unwrap_or_else(|e| panic!("{input:?}: {e}")).to_string()
}

fn err(input: &str) -> ParseError {
    Domain::parse(input).expect_err(input)
}

#[test]
fn one_spelling() {
    assert_eq!(ok("Example.COM"), "example.com");
    assert_eq!(ok("  example.com.  "), "example.com");
    assert_eq!(ok("www.example.co.uk"), "www.example.co.uk");
    assert_eq!(ok("xn--bcher-kva.de"), "xn--bcher-kva.de");
    assert_eq!(err("bücher.example"), ParseError::NoRegistrableDomain);
}

#[test]
fn unicode_is_stored_as_punycode_and_shown_both_ways() {
    let d = Domain::parse("Bücher.de").unwrap();
    assert_eq!(d.as_str(), "xn--bcher-kva.de");
    assert_eq!(d.to_unicode(), "bücher.de");
    // a Cyrillic lookalike is a different domain, never folded onto the Latin one
    assert_ne!(ok("dіscord.com"), "discord.com");
}

#[test]
fn registrable_domain_follows_the_public_suffix_list() {
    assert_eq!(Domain::parse("a.b.example.co.uk").unwrap().registrable(), "example.co.uk");
    // github.io is a private suffix: every user's site is its own registrable domain
    assert_eq!(Domain::parse("x.scam.github.io").unwrap().registrable(), "scam.github.io");
}

#[test]
fn lookup_keys_walk_up_to_the_registrable_domain() {
    let d = Domain::parse("a.b.example.com").unwrap();
    assert_eq!(d.lookup_keys().collect::<Vec<_>>(), ["a.b.example.com", "b.example.com", "example.com"]);
    let d = Domain::parse("example.com").unwrap();
    assert_eq!(d.lookup_keys().collect::<Vec<_>>(), ["example.com"]);
    let d = Domain::parse("x.scam.github.io").unwrap();
    assert_eq!(d.lookup_keys().collect::<Vec<_>>(), ["x.scam.github.io", "scam.github.io"]);
}

#[test]
fn refuses_suffixes_unknown_suffixes_and_bad_names() {
    for suffix in ["com", "co.uk", "github.io", "localhost", "example.invalidtld", "intranet"] {
        assert_eq!(err(suffix), ParseError::NoRegistrableDomain, "{suffix}");
    }
    for bad in
        ["exa mple.com", "exa_mple.com", "-example.com", "example-.com", "a..com", "example.com/", "*.example.com"]
    {
        assert_eq!(err(bad), ParseError::InvalidDomain, "{bad}");
    }
    assert_eq!(err(&format!("{}.com", "a".repeat(64))), ParseError::InvalidDomain);
}

#[test]
fn refuses_ip_addresses() {
    for ip in ["127.0.0.1", "::1", "[::1]", "10.0.0.1."] {
        assert_eq!(err(ip), ParseError::IpAddress, "{ip}");
    }
}

#[test]
fn refuses_empty_long_and_control_input() {
    assert_eq!(err(""), ParseError::Empty);
    assert_eq!(err("   "), ParseError::Empty);
    assert_eq!(err("exam\nple.com"), ParseError::ControlCharacter);
    assert_eq!(err("example.com\u{0}"), ParseError::ControlCharacter);
    let long = format!("{}example.com", "a.".repeat(130));
    assert_eq!(err(&long), ParseError::TooLong { max: 253 });
    assert_eq!(err(&"a".repeat(2000)), ParseError::TooLong { max: 1024 });
}
