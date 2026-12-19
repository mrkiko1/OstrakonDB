//! Secrets at rest: everything sealed here is encrypted with XChaCha20-Poly1305 under the server's
//! master key, which lives in a file outside the database and its backups.

mod evidence;
mod seal;

pub use evidence::{EvidenceDir, StoredFile};
pub use seal::{Purpose, Vault, VaultError};
