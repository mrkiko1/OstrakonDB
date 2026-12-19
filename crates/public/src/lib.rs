//! The public server: the keyed `/v1` API and feed that apps and bots use, and the `/site` routes the site's
//! pages call with a session cookie. Every route is listed in the `OpenAPI` document, which the
//! TypeScript client is generated from.

mod answer;
mod dns;
mod dto;
mod key;
mod review_copy;
mod router;
mod session;
pub mod site;
mod state;
pub mod v1;

pub use router::{openapi, router};
pub use state::{DiscordConfig, Limits, PublicConfig, PublicState, RefreshError};
