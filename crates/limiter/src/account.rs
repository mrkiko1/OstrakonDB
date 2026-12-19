use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use moka::sync::Cache;
use ostrakon_domain::Limits;
use time::{Date, OffsetDateTime};
use uuid::Uuid;

/// Accounts tracked at once; past this the least used are forgotten and reloaded when they return.
const MAX_ACCOUNTS: u64 = 100_000;
/// An account idle this long is forgotten. Its monthly count is already saved by then.
const IDLE: Duration = Duration::from_secs(600);

/// Which limit a request ran into.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Which {
    Second,
    Minute,
    Month,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limited {
    pub which: Which,
    pub retry_after: u64,
    pub limit: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// Counted. What is left of the month after this request.
    Allowed {
        remaining_month: u64,
    },
    Limited(Limited),
    /// The month's count from before this process started is not loaded yet: read it from the
    /// database, pass it to `seed`, and ask again.
    NeedsBaseline,
}

#[derive(Debug, Default)]
struct Counts {
    second: (i64, u32),
    minute: (i64, u32),
    month: Option<(Date, u64)>,
}

/// Limits per account: per second and minute in fixed windows, and per calendar month (UTC).
#[derive(Debug)]
pub struct AccountLimiter {
    accounts: Cache<Uuid, Arc<Mutex<Counts>>>,
    /// Lookups counted since the last save, per account and day.
    unsaved: Mutex<HashMap<(Uuid, Date), i64>>,
}

impl Default for AccountLimiter {
    fn default() -> Self {
        Self {
            accounts: Cache::builder().max_capacity(MAX_ACCOUNTS).time_to_idle(IDLE).build(),
            unsaved: Mutex::default(),
        }
    }
}

impl AccountLimiter {
    /// Counts one request of `items` lookups at `now`. A batch counts once against the second and
    /// the minute and once per item against the month. Checking and counting happen under one lock,
    /// so parallel requests can never pass a limit together.
    pub fn check(&self, account: Uuid, limits: &Limits, items: u32, now: OffsetDateTime) -> Verdict {
        let counts = self.accounts.get_with(account, Arc::default);
        let mut c = counts.lock().unwrap_or_else(PoisonError::into_inner);
        let today = now.date();
        let month_start = today.replace_day(1).unwrap_or(today);
        let used = match c.month {
            Some((month, used)) if month == month_start => used,
            _ => return Verdict::NeedsBaseline,
        };
        let (second, minute) = (now.unix_timestamp(), now.unix_timestamp().div_euclid(60));
        let in_second = if c.second.0 == second { c.second.1 } else { 0 };
        let in_minute = if c.minute.0 == minute { c.minute.1 } else { 0 };
        let items64 = u64::from(items);
        let limited = if in_second >= limits.per_second {
            Some((Which::Second, 1, u64::from(limits.per_second)))
        } else if in_minute >= limits.per_minute {
            Some((Which::Minute, 60 - u64::from(now.second()), u64::from(limits.per_minute)))
        } else if used + items64 > limits.per_month {
            Some((Which::Month, seconds_to_next_month(now), limits.per_month))
        } else {
            None
        };
        if let Some((which, retry_after, limit)) = limited {
            return Verdict::Limited(Limited { which, retry_after, limit });
        }
        c.second = (second, in_second + 1);
        c.minute = (minute, in_minute + 1);
        c.month = Some((month_start, used + items64));
        drop(c);
        let mut unsaved = self.unsaved.lock().unwrap_or_else(PoisonError::into_inner);
        *unsaved.entry((account, today)).or_default() += i64::from(items);
        Verdict::Allowed { remaining_month: limits.per_month - used - items64 }
    }

    /// Sets the month's count read from the database. Counts made here since then are added on top,
    /// so seeding late never loses any.
    pub fn seed(&self, account: Uuid, now: OffsetDateTime, saved: u64) {
        let counts = self.accounts.get_with(account, Arc::default);
        let mut c = counts.lock().unwrap_or_else(PoisonError::into_inner);
        let today = now.date();
        let month_start = today.replace_day(1).unwrap_or(today);
        if !matches!(c.month, Some((month, _)) if month == month_start) {
            let unsaved = self.unsaved.lock().unwrap_or_else(PoisonError::into_inner);
            let pending: i64 =
                unsaved.iter().filter(|((a, d), _)| *a == account && *d >= month_start).map(|(_, n)| *n).sum();
            c.month = Some((month_start, saved + pending.unsigned_abs()));
        }
    }

    /// Takes the counts made since the last call, for saving.
    pub fn take_unsaved(&self) -> Vec<(Uuid, Date, i64)> {
        let mut unsaved = self.unsaved.lock().unwrap_or_else(PoisonError::into_inner);
        unsaved.drain().map(|((a, d), n)| (a, d, n)).collect()
    }

    /// Puts counts back after a failed save, so the next save carries them.
    pub fn restore_unsaved(&self, rows: Vec<(Uuid, Date, i64)>) {
        let mut unsaved = self.unsaved.lock().unwrap_or_else(PoisonError::into_inner);
        for (a, d, n) in rows {
            *unsaved.entry((a, d)).or_default() += n;
        }
    }
}

fn seconds_to_next_month(now: OffsetDateTime) -> u64 {
    let (y, m) = if now.month() == time::Month::December {
        (now.year() + 1, 1)
    } else {
        (now.year(), u8::from(now.month()) + 1)
    };
    let next = Date::from_calendar_date(y, time::Month::try_from(m).unwrap_or(time::Month::January), 1)
        .map_or(now, |d| d.midnight().assume_utc());
    (next - now).whole_seconds().max(1).unsigned_abs()
}

#[cfg(test)]
mod tests {
    use ostrakon_domain::Plan;
    use time::macros::datetime;

    use super::*;

    fn seeded(at: OffsetDateTime, used: u64) -> (AccountLimiter, Uuid) {
        let l = AccountLimiter::default();
        let a = Uuid::from_u128(1);
        assert_eq!(l.check(a, &Plan::Free.limits(), 1, at), Verdict::NeedsBaseline);
        l.seed(a, at, used);
        (l, a)
    }

    #[test]
    fn second_and_minute_windows() {
        let free = Plan::Free.limits();
        let t = datetime!(2026-12-19 12:00:00 UTC);
        let (l, a) = seeded(t, 0);
        for _ in 0..5 {
            assert!(matches!(l.check(a, &free, 1, t), Verdict::Allowed { .. }));
        }
        assert!(matches!(
            l.check(a, &free, 1, t),
            Verdict::Limited(Limited { which: Which::Second, retry_after: 1, .. })
        ));
        let mut allowed = 5;
        for s in 1..60 {
            for _ in 0..5 {
                if matches!(l.check(a, &free, 1, t + time::Duration::seconds(s)), Verdict::Allowed { .. }) {
                    allowed += 1;
                }
            }
        }
        assert_eq!(allowed, 120, "the minute caps at 120");
        assert!(matches!(l.check(a, &free, 1, t + time::Duration::seconds(60)), Verdict::Allowed { .. }));
    }

    #[test]
    fn month_counts_items_and_includes_what_was_saved() {
        let free = Plan::Free.limits();
        let t = datetime!(2026-12-31 23:59:00 UTC);
        let (l, a) = seeded(t, 299_990);
        assert_eq!(l.check(a, &free, 10, t), Verdict::Allowed { remaining_month: 0 });
        let Verdict::Limited(limited) = l.check(a, &free, 1, t + time::Duration::seconds(1)) else { panic!() };
        assert_eq!((limited.which, limited.retry_after), (Which::Month, 59));
        // a new month needs its own baseline
        assert_eq!(l.check(a, &free, 1, datetime!(2027-01-01 00:00:00 UTC)), Verdict::NeedsBaseline);
        assert_eq!(l.take_unsaved(), vec![(a, t.date(), 10)]);
        assert!(l.take_unsaved().is_empty());
    }

    #[test]
    fn seeding_late_keeps_counts_made_meanwhile() {
        let free = Plan::Free.limits();
        let t = datetime!(2026-12-19 12:00:00 UTC);
        let (l, a) = seeded(t, 100);
        l.check(a, &free, 50, t);
        l.seed(a, t, 999_999);
        assert_eq!(
            l.check(a, &free, 1, t + time::Duration::seconds(1)),
            Verdict::Allowed { remaining_month: 300_000 - 151 }
        );
    }

    #[test]
    fn parallel_requests_never_pass_the_second_together() {
        let partner = Plan::Partner.limits();
        let t = datetime!(2026-12-19 12:00:00 UTC);
        let (l, a) = seeded(t, 0);
        let l = Arc::new(l);
        let threads: Vec<_> = (0..8)
            .map(|_| {
                let l = Arc::clone(&l);
                std::thread::spawn(move || {
                    (0..20).filter(|_| matches!(l.check(a, &partner, 1, t), Verdict::Allowed { .. })).count()
                })
            })
            .collect();
        let allowed: usize = threads.into_iter().map(|t| t.join().unwrap()).sum();
        assert_eq!(allowed, 50);
    }
}
