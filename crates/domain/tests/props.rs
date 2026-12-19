//! Normalization never panics, and normalizing twice changes nothing.

use ostrakon_domain::{Domain, Email, Url};
use proptest::prelude::*;

const HOSTISH: &str = "[a-zA-Z0-9.\\-_ äüßіо]{0,40}\\.(com|co\\.uk|github\\.io|de|xn--p1ai)";
const PATHISH: &str = "(/[a-zA-Z0-9%~._\\-é]{0,12}){0,5}";

proptest! {
    #[test]
    fn never_panics(s in "\\PC{0,300}") {
        let _ = Domain::parse(&s);
        let _ = Url::parse(&s);
        let _ = Email::parse(&s);
    }

    #[test]
    fn domain_is_idempotent(s in HOSTISH) {
        if let Ok(d) = Domain::parse(&s) {
            prop_assert_eq!(Domain::parse(d.as_str()).unwrap(), d.clone());
            prop_assert_eq!(Domain::parse(&d.to_unicode()).unwrap(), d);
        }
    }

    #[test]
    fn url_is_idempotent(host in HOSTISH, path in PATHISH, https in any::<bool>()) {
        let scheme = if https { "https" } else { "http" };
        if let Ok(u) = Url::parse(&format!("{scheme}://{host}{path}?q=1#f")) {
            let kept = u.clone().keeping_query();
            prop_assert_eq!(Url::parse(&format!("https://{kept}")).unwrap().keeping_query(), kept.clone());
            let bare = Url::parse(&format!("https://{u}")).unwrap();
            prop_assert_eq!(bare.as_str(), u.as_str());
            prop_assert!(u.as_str().starts_with(u.host().as_str()));
        }
    }

    #[test]
    fn email_is_idempotent(local in "[a-zA-Z0-9.+_\\-]{1,20}", host in HOSTISH) {
        if let Ok(e) = Email::parse(&format!("{local}@{host}")) {
            prop_assert_eq!(Email::parse(e.as_str()).unwrap(), e);
        }
    }
}
