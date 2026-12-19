//! The index being served. A new one is written beside the old and swapped in whole, so a lookup
//! sees one or the other and never half of each.

use std::io::Write;
use std::path::PathBuf;
use std::sync::{Arc, PoisonError, RwLock};

use memmap2::Mmap;
use ostrakon_domain::{DHash, Domain, Sha256, Url};

use crate::read::{Index, IndexError, Near};
use crate::record::{Record, domain_key, url_key};

/// Most near copies returned for one image.
pub const NEAR_LIMIT: usize = 10;

#[derive(Debug)]
pub struct Matcher {
    path: PathBuf,
    current: RwLock<Arc<Index<Mmap>>>,
}

impl Matcher {
    /// Writes `bytes` to `path` and serves them.
    pub fn create(path: PathBuf, bytes: &[u8]) -> Result<Self, IndexError> {
        let index = write_and_open(&path, bytes)?;
        Ok(Self { path, current: RwLock::new(Arc::new(index)) })
    }

    /// Swaps in a newer index. Lookups already running finish on the old one.
    pub fn replace(&self, bytes: &[u8]) -> Result<(), IndexError> {
        let index = Arc::new(write_and_open(&self.path, bytes)?);
        *self.current.write().unwrap_or_else(PoisonError::into_inner) = index;
        Ok(())
    }

    #[must_use]
    pub fn current(&self) -> Arc<Index<Mmap>> {
        Arc::clone(&self.current.read().unwrap_or_else(PoisonError::into_inner))
    }

    /// The most specific listing of this host or a parent down to its registrable domain, with the
    /// name it is listed under.
    #[must_use]
    pub fn find_domain<'a>(&self, domain: &'a Domain) -> Option<(Record, &'a str)> {
        let index = self.current();
        domain.lookup_keys().find_map(|name| index.get(&domain_key(name)).map(|r| (r, name)))
    }

    /// The listing of this link, with the spelling it is listed under. Listings of its host are
    /// `find_domain`'s to find.
    #[must_use]
    pub fn find_url(&self, url: &Url) -> Option<(Record, String)> {
        let index = self.current();
        url.lookup_keys().into_iter().find_map(|value| index.get(&url_key(&value)).map(|r| (r, value)))
    }

    /// The listing of exactly this file.
    #[must_use]
    pub fn find_image(&self, sha256: Sha256) -> Option<Record> {
        self.current().get(&sha256.0)
    }

    #[must_use]
    pub fn near(&self, dhash: DHash, max: u32) -> Vec<Near> {
        self.current().near(dhash, max, NEAR_LIMIT)
    }
}

fn write_and_open(path: &std::path::Path, bytes: &[u8]) -> Result<Index<Mmap>, IndexError> {
    let partial = path.with_extension("part");
    let mut file = std::fs::File::create(&partial)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    std::fs::rename(&partial, path)?;
    Index::open(path)
}
