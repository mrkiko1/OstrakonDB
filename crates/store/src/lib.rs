//! `OstrakonDB`'s PostgreSQL: the migrations and every query. Queries are checked against the schema
//! at build time from the cache in `.sqlx`; `moon run store:prepare` refreshes it.

mod connect;
mod entries;

pub use connect::{MIGRATOR, Store};
pub use entries::{Added, Entry, NEAR_LIMIT, Near};
