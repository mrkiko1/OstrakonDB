use ostrakon_hashing::ImageHashes;

use crate::{Domain, EntryKind, Url};

/// The normalized thing an entry identifies.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Subject {
    Domain(Domain),
    Url(Url),
    Image(ImageHashes),
}

impl Subject {
    #[must_use]
    pub const fn kind(&self) -> EntryKind {
        match self {
            Self::Domain(_) => EntryKind::Domain,
            Self::Url(_) => EntryKind::Url,
            Self::Image(_) => EntryKind::Image,
        }
    }

    /// The stored text of a domain or URL; images have none.
    #[must_use]
    pub fn value(&self) -> Option<&str> {
        match self {
            Self::Domain(d) => Some(d.as_str()),
            Self::Url(u) => Some(u.as_str()),
            Self::Image(_) => None,
        }
    }
}
