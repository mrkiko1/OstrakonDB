//! The staff server: review, appeals, entries, submitters, host lists and the audit log. It runs on
//! its own port and its code never ships with the public site.

mod router;
mod routes;
mod session;
mod state;

pub use router::{openapi, router};
pub use state::{StaffConfig, StaffState};
