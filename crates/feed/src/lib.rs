//! What consumers receive: one JSON line per change, full snapshots, and an Ed25519 signature on
//! every manifest and changes response so a tampered or replayed feed is detected.

mod line;
mod sign;
mod snapshot;

pub use line::{entry_object, render};
pub use sign::{FeedSigner, SIGNATURE_HEADER, SignError, verify};
pub use snapshot::{SnapshotFile, write_snapshot};
