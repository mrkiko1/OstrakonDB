use std::hash::Hash;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use moka::sync::Cache;

/// A fixed-window limit for anything without an account: an IP address, an email being signed in to.
#[derive(Debug)]
pub struct KeyedLimiter<K: Hash + Eq + Send + Sync + 'static> {
    limit: u32,
    window: i64,
    windows: Cache<K, Arc<Mutex<(i64, u32)>>>,
}

impl<K: Hash + Eq + Send + Sync + Clone + 'static> KeyedLimiter<K> {
    /// A limit per minute. Keeps at most `capacity` keys.
    #[must_use]
    pub fn new(per_minute: u32, capacity: u64) -> Self {
        Self::per(per_minute, Duration::from_secs(60), capacity)
    }

    /// A limit per `window` of whole seconds. Keys are kept for two windows after their last use.
    #[must_use]
    pub fn per(limit: u32, window: Duration, capacity: u64) -> Self {
        Self {
            limit,
            window: i64::try_from(window.as_secs()).unwrap_or(i64::MAX).max(1),
            windows: Cache::builder().max_capacity(capacity).time_to_idle(window.saturating_mul(2)).build(),
        }
    }

    /// Counts a try at `unix_seconds`. `Err` carries the seconds until the next window.
    pub fn check(&self, key: K, unix_seconds: i64) -> Result<(), u64> {
        let window = self.windows.get_with(key, Arc::default);
        let mut w = window.lock().unwrap_or_else(PoisonError::into_inner);
        let now = unix_seconds.div_euclid(self.window);
        if w.0 != now {
            *w = (now, 0);
        }
        if w.1 >= self.limit {
            return Err((self.window - unix_seconds.rem_euclid(self.window)).unsigned_abs());
        }
        w.1 += 1;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::KeyedLimiter;

    #[test]
    fn counts_per_key_per_window() {
        let l = KeyedLimiter::new(2, 10);
        assert_eq!(l.check("a", 120), Ok(()));
        assert_eq!(l.check("a", 130), Ok(()));
        assert_eq!(l.check("a", 150), Err(30));
        assert_eq!(l.check("b", 150), Ok(()));
        assert_eq!(l.check("a", 180), Ok(()));
        let hourly = KeyedLimiter::per(1, Duration::from_secs(3600), 10);
        assert_eq!(hourly.check("a", 3600), Ok(()));
        assert_eq!(hourly.check("a", 7199), Err(1));
    }
}
