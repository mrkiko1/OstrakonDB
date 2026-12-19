use ostrakon_domain::{ActorKind, Category, ChangeOp, EntryKind, StaffRole, Status, Verdict};
use time::Duration;

#[test]
fn every_label_round_trips_through_text_and_json() {
    fn check<T>(all: &[T])
    where
        T: Copy + PartialEq + std::fmt::Debug + std::fmt::Display + std::str::FromStr + serde::Serialize,
        T: serde::de::DeserializeOwned,
    {
        for &v in all {
            assert_eq!(v.to_string().parse::<T>().ok(), Some(v));
            let json = serde_json::to_string(&v).unwrap();
            assert_eq!(json, format!("\"{v}\""));
            assert_eq!(serde_json::from_str::<T>(&json).unwrap(), v);
        }
        assert!("Unknown".parse::<T>().is_err());
    }
    check(Category::ALL);
    check(EntryKind::ALL);
    check(Status::ALL);
    check(ActorKind::ALL);
    check(Verdict::ALL);
    check(StaffRole::ALL);
    check(ChangeOp::ALL);
}

#[test]
fn categories_match_the_plan() {
    let labels: Vec<_> = Category::ALL.iter().map(|c| c.label()).collect();
    assert_eq!(
        labels,
        [
            "casino",
            "crypto",
            "gift-phishing",
            "qr-login",
            "fake-staff",
            "investment",
            "job-offer",
            "adult-bait",
            "malware",
            "spam"
        ]
    );
    assert!(!Category::AdultBait.takes_images());
    assert_eq!(Category::ALL.iter().filter(|c| !c.takes_images()).count(), 1);
}

#[test]
fn tiers_come_from_human_approvals() {
    assert_eq!(Status::earned(0, true), None);
    assert_eq!(Status::earned(1, false), Some(Status::Confirmed));
    assert_eq!(Status::earned(1, true), Some(Status::Verified));
    assert_eq!(Status::earned(2, false), Some(Status::Verified));
    let published: Vec<_> = Status::ALL.iter().copied().filter(|s| s.is_published()).collect();
    assert_eq!(published, Status::PUBLISHED);
}

#[test]
fn lifetimes() {
    assert_eq!(EntryKind::Domain.lifetime(), Duration::days(90));
    assert_eq!(EntryKind::Url.lifetime(), Duration::days(90));
    assert_eq!(EntryKind::Image.lifetime(), Duration::days(365));
}
