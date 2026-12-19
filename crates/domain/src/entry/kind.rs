use time::Duration;

use crate::label::labelled;

labelled! {
    /// What an entry identifies.
    pub enum EntryKind in "entry_kind" {
        Domain = "domain",
        Url = "url",
        Image = "image",
    }
}

impl EntryKind {
    /// How long a published entry stays without a sighting before it expires.
    #[must_use]
    pub const fn lifetime(self) -> Duration {
        match self {
            Self::Domain | Self::Url => Duration::days(90),
            Self::Image => Duration::days(365),
        }
    }
}
