//! What `OstrakonDB` knows about scam entries, independent of storage and transport: the entry
//! types and trust tiers, and the one normalized form of every domain, URL and email address.
//! Nothing here does I/O.

mod entry;
mod feed;
mod label;
mod normalize;
mod review;
mod staff;

pub use entry::{Category, EntryKind, Status, Subject};
pub use feed::ChangeOp;
pub use label::UnknownLabel;
pub use normalize::{Domain, Email, MAX_DOMAIN, MAX_EMAIL, MAX_URL, ParseError, Url};
pub use ostrakon_hashing::{DHash, ImageHashes, NEAR_BITS, Sha256};
pub use review::{ActorKind, Verdict};
pub use staff::StaffRole;
