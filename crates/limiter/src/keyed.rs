use std::hash::Hash;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use moka::sync::Cache;

/// A per-minute limit for anything without an account: an IP address, an email being signed in to.
#[derive(Debug)]
pub struct KeyedLimiter<K: Hash + Eq + Send + Sync + 'static> {
    per_minute: u32,
    windows: Cache<K, Arc<Mutex<(i64, u32)>>>,
}

impl<K: Hash + Eq + Send + Sync + Clone + 'static> KeyedLimiter<K> {
    /// Keeps at most `capacity` keys, each for two minutes after its last use.
    #[must_use]
    pub fn new(per_minute: u32, capacity: u64) -> Self {
        Self {
            per_minute,
            windows: Cache::builder().max_capacity(capacity).time_to_idle(Duration::from_secs(120)).build(),
        }
    }

    /// Counts a try at `unix_seconds`. `Err` carries the seconds until the next minute.
    pub fn check(&self, key: K, unix_seconds: i64) -> Result<(), u64> {
        let window = self.windows.get_with(key, Arc::default);
        let mut w = window.lock().unwrap_or_else(PoisonError::into_inner);
        let minute = unix_seconds.div_euclid(60);
        if w.0 != minute {
            *w = (minute, 0);
        }
        if w.1 >= self.per_minute {
            return Err((60 - unix_seconds.rem_euclid(60)).unsigned_abs());
        }
        w.1 += 1;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::KeyedLimiter;

    #[test]
    fn counts_per_key_per_minute() {
        let l = KeyedLimiter::new(2, 10);
        assert_eq!(l.check("a", 120), Ok(()));
        assert_eq!(l.check("a", 130), Ok(()));
        assert_eq!(l.check("a", 150), Err(30));
        assert_eq!(l.check("b", 150), Ok(()));
        assert_eq!(l.check("a", 180), Ok(()));
    }
}
