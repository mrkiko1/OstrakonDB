use ostrakon_domain::{Domain, Url, lookalike};

fn brand(name: &str) -> Option<&'static str> {
    lookalike(&Domain::parse(name).unwrap())
}

#[test]
fn disguises_are_named() {
    // Cyrillic i and o, digits, rn for m, l for i
    for (name, want) in [
        ("d\u{456}scord.com", "discord"),
        ("disc\u{43e}rd-gift.ru", "discord"),
        ("d1sc0rd.gift", "discord"),
        ("dlscord-nitro.com", "discord"),
        ("stearncommunity.com", "steamcommunity"),
        ("login.n1tro-free.xyz", "nitro"),
    ] {
        assert_eq!(brand(name), Some(want), "{name}");
    }
}

#[test]
fn honest_names_and_the_brands_themselves_are_not() {
    for name in
        ["discord.com", "cdn.discordapp.com", "steamcommunity.com", "steamboat.com", "example.com", "bank.co.uk"]
    {
        assert_eq!(brand(name), None, "{name}");
    }
}

#[test]
fn punycode_and_unicode_are_one_name() {
    let unicode = Domain::parse("B\u{fc}CHER.example.com").unwrap();
    assert_eq!(unicode, Domain::parse("xn--bcher-kva.example.com").unwrap());
}

#[test]
fn a_query_is_a_second_spelling_without_tracking() {
    let url = Url::parse("https://drive.google.com/open?utm_source=x&id=abc&fbclid=1").unwrap();
    assert_eq!(url.as_str(), "drive.google.com/open");
    assert_eq!(url.lookup_keys(), ["drive.google.com/open?id=abc", "drive.google.com/open"]);
    assert_eq!(url.clone().keeping_query().as_str(), "drive.google.com/open?id=abc");
    assert_eq!(Url::parse("https://a.com/x?gclid=1").unwrap().lookup_keys(), ["a.com/x"]);
    assert!(Url::parse("https://bit.ly/abc").unwrap().is_shortened());
    assert!(!Url::parse("https://bit.ly/").unwrap().is_shortened());
}

#[test]
fn underscores_only_below_the_registered_name() {
    assert!(Domain::parse("a_b.example.com").is_ok());
    assert!(Domain::parse("a_b.com").is_err());
}

#[test]
fn an_id_or_token_in_a_kept_query_is_flagged_too() {
    for link in [
        "https://drive.google.com/open?u=123456789012345678",
        "https://docs.google.com/a?t=abc123def456ghi789jkl012mno",
    ] {
        let kept = Url::parse(link).unwrap().keeping_query();
        assert!(kept.needs_care(), "{kept}");
        assert!(Url::parse(&format!("https://{kept}")).unwrap().keeping_query().needs_care(), "{kept}");
    }
    assert!(!Url::parse("https://drive.google.com/open?id=abc").unwrap().keeping_query().needs_care());
}
