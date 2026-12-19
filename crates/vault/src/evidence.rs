//! Review copies of images: each file is encrypted under its own random key, and that key is sealed
//! with the master key and kept in the database. Deleting the row and the file leaves nothing.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::{Purpose, Vault, VaultError};

/// A file just written: its name in the directory and its sealed key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredFile {
    pub file_name: String,
    pub sealed_key: Vec<u8>,
}

/// The directory of encrypted review copies. It is never backed up.
#[derive(Debug, Clone)]
pub struct EvidenceDir {
    dir: PathBuf,
    vault: Arc<Vault>,
}

impl EvidenceDir {
    #[must_use]
    pub fn new(dir: PathBuf, vault: Arc<Vault>) -> Self {
        Self { dir, vault }
    }

    /// Encrypts and writes a copy under a random name. The file is complete before it gets its name,
    /// so a crash never leaves half a file behind under a real name.
    pub async fn write(&self, plaintext: &[u8]) -> Result<StoredFile, VaultError> {
        let key = Vault::random_key()?;
        let sealed = Vault::new(&key).seal(Purpose::File, plaintext)?;
        let sealed_key = self.vault.seal(Purpose::FileKey, &key)?;
        let mut name = [0; 16];
        getrandom::fill(&mut name).map_err(|_| VaultError::Random)?;
        let file_name = data_encoding::HEXLOWER.encode(&name);
        let partial = self.dir.join(format!("{file_name}.part"));
        tokio::fs::write(&partial, sealed).await?;
        tokio::fs::rename(&partial, self.path(&file_name)?).await?;
        Ok(StoredFile { file_name, sealed_key })
    }

    pub async fn read(&self, file_name: &str, sealed_key: &[u8]) -> Result<Vec<u8>, VaultError> {
        let key: [u8; 32] =
            self.vault.open(Purpose::FileKey, sealed_key)?.try_into().map_err(|_| VaultError::Tampered)?;
        let sealed = tokio::fs::read(self.path(file_name)?).await?;
        Vault::new(&key).open(Purpose::File, &sealed)
    }

    /// Deletes a copy. A file already gone counts as deleted.
    pub async fn delete(&self, file_name: &str) -> Result<(), VaultError> {
        match tokio::fs::remove_file(self.path(file_name)?).await {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.into()),
            _ => Ok(()),
        }
    }

    /// Every file in the directory, finished or not, for the sweep that removes leftovers.
    pub async fn list(&self) -> Result<Vec<(String, std::time::SystemTime)>, VaultError> {
        let mut out = Vec::new();
        let mut dir = tokio::fs::read_dir(&self.dir).await?;
        while let Some(item) = dir.next_entry().await? {
            let modified = item.metadata().await?.modified()?;
            if let Some(name) = item.file_name().to_str() {
                out.push((name.to_owned(), modified));
            }
        }
        Ok(out)
    }

    /// Names are 32 hex digits, so no name can reach outside the directory.
    fn path(&self, file_name: &str) -> Result<PathBuf, VaultError> {
        let base = file_name.strip_suffix(".part").unwrap_or(file_name);
        if base.len() != 32 || !base.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(VaultError::Tampered);
        }
        Ok(Path::new(&self.dir).join(file_name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn round_trip_and_delete() {
        let dir = std::env::temp_dir().join(format!("ostrakon-evidence-{}", std::process::id()));
        tokio::fs::create_dir_all(&dir).await.unwrap();
        let evidence = EvidenceDir::new(dir.clone(), Arc::new(Vault::new(&[1; 32])));
        let file = evidence.write(b"png bytes").await.unwrap();
        let on_disk = tokio::fs::read(dir.join(&file.file_name)).await.unwrap();
        assert!(!on_disk.windows(9).any(|w| w == b"png bytes"), "the file is encrypted");
        assert_eq!(evidence.read(&file.file_name, &file.sealed_key).await.unwrap(), b"png bytes");
        evidence.delete(&file.file_name).await.unwrap();
        evidence.delete(&file.file_name).await.unwrap();
        assert!(evidence.read(&file.file_name, &file.sealed_key).await.is_err());
        assert!(evidence.read("../../etc/passwd", &file.sealed_key).await.is_err());
        tokio::fs::remove_dir_all(dir).await.unwrap();
    }
}
