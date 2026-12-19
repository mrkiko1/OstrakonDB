use std::time::Duration;

use sqlx::PgPool;
use sqlx::migrate::Migrator;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

/// The schema, embedded at build time. Migrations only ever add, so the previous build still runs.
pub static MIGRATOR: Migrator = sqlx::migrate!();

/// How long a request waits for a free connection before it fails.
const ACQUIRE_TIMEOUT: Duration = Duration::from_secs(5);
/// How long one statement may run before Postgres cancels it.
const STATEMENT_TIMEOUT: &str = "5s";

/// A pool of connections to one database.
#[derive(Debug, Clone)]
pub struct Store {
    pub(crate) pool: PgPool,
}

impl Store {
    /// Connects with bounded waits: every statement is cancelled after 5 seconds.
    pub async fn connect(url: &str, max_connections: u32) -> Result<Self, sqlx::Error> {
        let options = url.parse::<PgConnectOptions>()?.options([("statement_timeout", STATEMENT_TIMEOUT)]);
        let pool = PgPoolOptions::new()
            .max_connections(max_connections)
            .acquire_timeout(ACQUIRE_TIMEOUT)
            .connect_with(options)
            .await?;
        Ok(Self { pool })
    }

    /// Wraps a pool someone else set up, as the tests do.
    #[must_use]
    pub const fn from_pool(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Applies the migrations this build has not seen. Safe to run from several processes at once:
    /// sqlx holds an advisory lock while it migrates.
    pub async fn migrate(&self) -> Result<(), sqlx::migrate::MigrateError> {
        MIGRATOR.run(&self.pool).await
    }
}

#[cfg(test)]
mod tests {
    use sqlx::ConnectOptions;
    use sqlx::postgres::PgConnectOptions;

    use super::{PgPoolOptions, Store};

    #[sqlx::test(migrations = false)]
    async fn every_statement_has_a_timeout(_: PgPoolOptions, options: PgConnectOptions) {
        let store = Store::connect(options.to_url_lossy().as_str(), 2).await.unwrap();
        let timeout: String = sqlx::query_scalar("show statement_timeout").fetch_one(&store.pool).await.unwrap();
        assert_eq!(timeout, "5s");
        let slow = sqlx::query("select pg_sleep(6)").execute(&store.pool).await.unwrap_err();
        assert!(slow.to_string().contains("statement timeout"), "{slow}");
    }
}
