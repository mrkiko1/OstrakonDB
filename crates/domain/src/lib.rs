//! What `OstrakonDB` knows about scam entries, independent of storage and transport: the entry
//! types and trust tiers, plans and limits, appeals, and the one normalized form of every domain,
//! URL and email address. Nothing here does I/O.

pub mod account;
pub mod appeal;
mod billing;
mod defang;
mod entry;
mod feed;
mod import;
pub mod intake;
mod label;
mod lookalike;
mod normalize;
mod plan;
mod review;
mod staff;

pub use appeal::{AppealProof, AppealStatus};
pub use billing::{Interval, SubscriptionStatus};
pub use defang::defang;
pub use entry::{Category, EntryKind, Status, Subject};
pub use feed::ChangeOp;
pub use import::ImportFilter;
pub use label::UnknownLabel;
pub use lookalike::lookalike;
pub use normalize::{Domain, Email, MAX_DOMAIN, MAX_EMAIL, MAX_URL, ParseError, SHORTENERS, Url};
pub use ostrakon_hashing::{DHash, ImageHashes, MAX_NEAR_BITS, NEAR_BITS, Sha256};
pub use plan::{Limits, Plan};
pub use review::{ActorKind, Verdict};
pub use staff::StaffRole;
