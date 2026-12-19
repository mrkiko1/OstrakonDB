//! Why a submission never becomes a candidate.

/// Reasons intake drops a submission. The messages are safe to show to the submitter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum Refusal {
    #[error("This domain can never be listed.")]
    NeverListed,
    #[error("Many people publish under this host, so it is listed by link only. Send the full link.")]
    SharedHost,
    #[error("This was removed after an appeal less than 90 days ago, so it cannot be listed again yet.")]
    RecentlyRevoked,
    #[error("Images cannot be filed as adult bait. That category takes domains and links only.")]
    AdultBaitImage,
}

/// How long a review copy of an image is kept at most.
pub const EVIDENCE_HOURS: i64 = 72;
/// How long a reviewer holds an item they opened.
pub const CLAIM_MINUTES: i64 = 10;
