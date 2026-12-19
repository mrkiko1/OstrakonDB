use ostrakon_domain::{ParseError, Url};

fn ok(input: &str) -> String {
    Url::parse(input).unwrap_or_else(|e| panic!("{input:?}: {e}")).to_string()
}

fn err(input: &str) -> ParseError {
    Url::parse(input).expect_err(input)
}

#[test]
fn keeps_only_host_port_and_path() {
    assert_eq!(ok("https://user:pass@Example.com/Login?next=/home#top"), "example.com/Login");
    assert_eq!(ok("http://example.com"), "example.com/");
    assert_eq!(ok("https://example.com:443/a"), "example.com/a");
    assert_eq!(ok("http://example.com:80/a"), "example.com/a");
    assert_eq!(ok("https://example.com:8443/a"), "example.com:8443/a");
    assert_eq!(ok("https://www.example.com/a/"), "www.example.com/a/");
}

#[test]
fn http_and_https_are_the_same_entry() {
    assert_eq!(ok("http://example.com/gift"), ok("https://example.com/gift"));
}

#[test]
fn equal_paths_are_equal_strings() {
    assert_eq!(ok("https://example.com/%7Euser/%41"), "example.com/~user/A");
    assert_eq!(ok("https://example.com/a%2fb"), "example.com/a%2Fb");
    assert_eq!(ok("https://example.com/a/./b/../c"), "example.com/a/c");
    assert_eq!(ok("https://example.com/caf\u{e9}"), "example.com/caf%C3%A9");
    assert_eq!(ok("https://example.com/100%"), "example.com/100%");
    assert_eq!(ok("https://BÜCHER.de/x"), "xn--bcher-kva.de/x");
}

#[test]
fn refuses_other_schemes_ips_and_garbage() {
    for scheme in ["ftp://example.com/a", "javascript:alert(1)", "data:text/html,hi", "file:///etc/passwd"] {
        assert_eq!(err(scheme), ParseError::Scheme, "{scheme}");
    }
    assert_eq!(err("https://127.0.0.1/a"), ParseError::IpAddress);
    assert_eq!(err("https://[::1]/a"), ParseError::IpAddress);
    assert_eq!(err("http://0x7f.1/"), ParseError::IpAddress);
    assert_eq!(err("example.com/login"), ParseError::InvalidUrl);
    assert_eq!(err("https://github.io/x"), ParseError::NoRegistrableDomain);
    assert_eq!(err("https://exa\tmple.com/"), ParseError::ControlCharacter);
    assert_eq!(err(&format!("https://example.com/{}", "a".repeat(2048))), ParseError::TooLong { max: 2048 });
}

#[test]
fn refuses_discord_attachment_links() {
    for link in [
        "https://cdn.discordapp.com/attachments/123456789012345678/123456789012345679/scam.png",
        "https://media.discordapp.net/attachments/1/2/a.png?width=100",
        "https://cdn.discordapp.com/ephemeral-attachments/1/2/a.png",
        "https://CDN.DISCORDAPP.COM/%61ttachments/1/2/a.png",
    ] {
        assert_eq!(err(link), ParseError::DiscordAttachment, "{link}");
    }
    assert_eq!(ok("https://cdn.discordapp.com/emojis/1.png"), "cdn.discordapp.com/emojis/1.png");
}

#[test]
fn flags_ids_and_tokens_for_the_reviewer() {
    let care = |s: &str| Url::parse(s).unwrap().needs_care();
    assert!(care("https://example.com/user/123456789012345678"));
    assert!(care("https://example.com/u-123456789012345678/claim"));
    assert!(!care("https://example.com/claim?user=123456789012345678"));
    assert!(care("https://example.com/r/Ab3dEf9hIj2kLm5nOp8qRs1t"));
    assert!(!care("https://example.com/free-nitro-gift-2026"));
    assert!(!care("https://example.com/order/1234567890"));
    assert!(!care("https://example.com/this-is-a-long-readable-slug"));
}
