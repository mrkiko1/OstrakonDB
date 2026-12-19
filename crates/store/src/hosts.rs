//! The never-list and the shared hosts, kept by admins.

use ostrakon_domain::Domain;
use serde_json::json;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::Store;
use crate::audit::append;

/// Which list a host is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostList {
    Never,
    Shared,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListedHost {
    pub host: String,
    pub reason: String,
    pub added_at: OffsetDateTime,
}

impl Store {
    pub async fn hosts(&self, list: HostList) -> Result<Vec<ListedHost>, sqlx::Error> {
        match list {
            HostList::Never => {
                sqlx::query_as!(
                    ListedHost,
                    r#"select domain as host, reason, added_at from never_list order by domain"#
                )
                .fetch_all(&self.pool)
                .await
            }
            HostList::Shared => {
                sqlx::query_as!(ListedHost, "select host, reason, added_at from shared_hosts order by host")
                    .fetch_all(&self.pool)
                    .await
            }
        }
    }

    /// Adds a host, or updates its reason.
    pub async fn add_host(&self, list: HostList, host: &Domain, reason: &str, by: Uuid) -> Result<(), sqlx::Error> {
        let mut tx = self.pool.begin().await?;
        match list {
            HostList::Never => {
                sqlx::query!(
                    "insert into never_list (domain, reason, added_by) values ($1, $2, $3)
                on conflict (domain) do update set reason = excluded.reason",
                    host.as_str(),
                    reason,
                    by
                )
                .execute(&mut *tx)
                .await?
            }
            HostList::Shared => {
                sqlx::query!(
                    "insert into shared_hosts (host, reason, added_by) values ($1, $2, $3)
                on conflict (host) do update set reason = excluded.reason",
                    host.as_str(),
                    reason,
                    by
                )
                .execute(&mut *tx)
                .await?
            }
        };
        let action = if list == HostList::Never { "never_list.add" } else { "shared_hosts.add" };
        append(&mut tx, Some(by), action, Some(host.as_str()), json!({ "reason": reason })).await?;
        tx.commit().await
    }

    pub async fn remove_host(&self, list: HostList, host: &str, by: Uuid) -> Result<bool, sqlx::Error> {
        let mut tx = self.pool.begin().await?;
        let done = match list {
            HostList::Never => sqlx::query!("delete from never_list where domain = $1", host).execute(&mut *tx).await?,
            HostList::Shared => {
                sqlx::query!("delete from shared_hosts where host = $1", host).execute(&mut *tx).await?
            }
        };
        if done.rows_affected() != 1 {
            return Ok(false);
        }
        let action = if list == HostList::Never { "never_list.remove" } else { "shared_hosts.remove" };
        append(&mut tx, Some(by), action, Some(host), json!({})).await?;
        tx.commit().await?;
        Ok(true)
    }
}
