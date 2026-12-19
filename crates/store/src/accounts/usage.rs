use time::{Date, OffsetDateTime};
use uuid::Uuid;

use crate::Store;

/// Lookups an account made on one day.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UsageRow {
    pub account: Uuid,
    pub day: Date,
    pub lookups: i64,
}

impl Store {
    /// Adds counted lookups in one statement. Rows for the same account and day add up.
    pub async fn add_usage(&self, rows: &[UsageRow]) -> Result<(), sqlx::Error> {
        if rows.is_empty() {
            return Ok(());
        }
        let accounts: Vec<Uuid> = rows.iter().map(|r| r.account).collect();
        let days: Vec<Date> = rows.iter().map(|r| r.day).collect();
        let counts: Vec<i64> = rows.iter().map(|r| r.lookups).collect();
        sqlx::query!(
            "insert into usage_daily (account_id, day, lookups)
            select a, d, sum(n)::bigint from unnest($1::uuid[], $2::date[], $3::bigint[]) as u(a, d, n)
            where exists (select 1 from accounts where id = a)
            group by a, d
            on conflict (account_id, day) do update set lookups = usage_daily.lookups + excluded.lookups",
            &accounts,
            &days,
            &counts
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    /// Lookups this calendar month, UTC.
    pub async fn month_usage(&self, account: Uuid) -> Result<i64, sqlx::Error> {
        let today = OffsetDateTime::now_utc().date();
        let first = today.replace_day(1).unwrap_or(today);
        sqlx::query_scalar!(
            r#"select coalesce(sum(lookups), 0)::bigint as "n!" from usage_daily where account_id = $1 and day >= $2"#,
            account,
            first
        )
        .fetch_one(&self.pool)
        .await
    }

    /// Lookups per day for the last 30 days, oldest first, today last.
    pub async fn daily_usage(&self, account: Uuid) -> Result<Vec<i64>, sqlx::Error> {
        sqlx::query_scalar!(
            r#"select coalesce(u.lookups, 0) as "n!"
            from generate_series(current_date - 29, current_date, interval '1 day') as g(day)
            left join usage_daily u on u.account_id = $1 and u.day = g.day::date
            order by g.day"#,
            account
        )
        .fetch_all(&self.pool)
        .await
    }
}
