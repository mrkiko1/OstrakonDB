use time::Duration;

use crate::label::labelled;

labelled! {
    /// Where an appeal stands. An open appeal never suspends its entry.
    pub enum AppealStatus in "appeal_status" {
        Open = "open",
        /// The entry was wrong: it is revoked and a removal goes out.
        Upheld = "upheld",
        Denied = "denied",
    }
}

labelled! {
    /// How the appellant showed the entry concerns them.
    pub enum AppealProof in "appeal_proof" {
        /// A TXT record on the listed domain.
        Dns = "dns",
        /// Nothing beyond the appeal itself; staff judge it.
        None = "none",
    }
}

/// How long an upheld appeal keeps an entry from being listed again without an admin.
pub const RELIST_AFTER: Duration = Duration::days(90);
/// Longest reason an appellant can give.
pub const MAX_REASON: usize = 2000;
/// The target answer time shown to appellants.
pub const ANSWER_DAYS: u8 = 7;
/// Where the TXT record for a domain appeal goes, under the domain itself.
pub const DNS_LABEL: &str = "_ostrakon";
