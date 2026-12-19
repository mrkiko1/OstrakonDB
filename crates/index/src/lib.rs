//! The compiled index: every published entry in one file that is mapped into memory, so a lookup
//! never touches the database. The format is versioned and described in README.md, so other
//! languages can read the same file out of a snapshot bundle.

mod bloom;
mod format;
mod matcher;
mod mih;
mod read;
mod record;
mod write;

pub use format::VERSION;
pub use matcher::{Matcher, NEAR_LIMIT};
pub use read::{Index, IndexError, Near};
pub use record::{Record, domain_key, url_key};
pub use write::build;
