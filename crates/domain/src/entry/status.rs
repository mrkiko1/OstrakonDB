use crate::label::labelled;

labelled! {
    /// Where an entry is in its life. Confirmed and verified are the published tiers: the tier is the
    /// confidence level, there is no score.
    pub enum Status in "entry_status" {
        /// Submitted or imported, unreviewed. Never leaves the server.
        Candidate = "candidate",
        /// One human reviewer approved it.
        Confirmed = "confirmed",
        /// Two human reviewers, or one and an independent source.
        Verified = "verified",
        Rejected = "rejected",
        /// Withdrawn, for example after an upheld appeal. Sent to consumers as a removal.
        Revoked = "revoked",
        /// Unseen for longer than its kind's lifetime. Sent to consumers as a removal.
        Expired = "expired",
    }
}

impl Status {
    /// The statuses consumers see as entries.
    pub const PUBLISHED: [Self; 2] = [Self::Confirmed, Self::Verified];

    #[must_use]
    pub const fn is_published(self) -> bool {
        matches!(self, Self::Confirmed | Self::Verified)
    }

    /// The tier earned by distinct human approvals, if any. Agent decisions never count here.
    #[must_use]
    pub const fn earned(human_approvals: u32, independent_source: bool) -> Option<Self> {
        match (human_approvals, independent_source) {
            (0, _) => None,
            (1, false) => Some(Self::Confirmed),
            _ => Some(Self::Verified),
        }
    }
}
