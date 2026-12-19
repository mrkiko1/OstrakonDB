//! What consumers receive: one JSON line per change, full snapshot bundles with a compiled index,
//! and Ed25519 signatures so a tampered or replayed feed is detected.

mod bundle;
mod line;
mod records;
mod sign;
mod snapshot;

pub use bundle::BUNDLE_FORMAT;
pub use line::{entry_object, render};
pub use records::{current_index, record};
pub use sign::{FeedSigner, SIGNATURE_HEADER, SignError, verify, verify_bundle};
pub use snapshot::{SnapshotFile, write_snapshot};
