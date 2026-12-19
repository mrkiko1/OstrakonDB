use ostrakon_domain::{Email, ParseError};

#[test]
fn one_spelling() {
    let e = |s: &str| Email::parse(s).unwrap().to_string();
    assert_eq!(e("  Alex.Doe+bots@Example.COM "), "alex.doe+bots@example.com");
    assert_eq!(e("a@bücher.de"), "a@xn--bcher-kva.de");
}

#[test]
fn refuses_what_no_account_needs() {
    for bad in [
        "alex",
        "@example.com",
        "alex@",
        "alex@@example.com",
        "a@b@example.com",
        "\"alex\"@example.com",
        "al ex@example.com",
        ".alex@example.com",
        "alex.@example.com",
        "al..ex@example.com",
        "alex@127.0.0.1",
        "alex@localhost",
        "alex@com",
    ] {
        assert_eq!(Email::parse(bad), Err(ParseError::InvalidEmail), "{bad}");
    }
    assert_eq!(Email::parse(&format!("{}@example.com", "a".repeat(65))), Err(ParseError::InvalidEmail));
    assert_eq!(Email::parse(&format!("a@{}.com", "b".repeat(250))), Err(ParseError::TooLong { max: 254 }));
    assert_eq!(Email::parse("a\r\n@example.com"), Err(ParseError::ControlCharacter));
}

#[test]
fn debug_output_hides_the_address() {
    assert_eq!(format!("{:?}", Email::parse("alex@example.com").unwrap()), "Email(..)");
}
