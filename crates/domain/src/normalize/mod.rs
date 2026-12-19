//! Every domain, URL and email address is reduced to one spelling before it is stored or looked up.
//! Input is trimmed; control characters, oversized input and anything ambiguous are refused.

mod domain;
mod email;
mod error;
mod input;
mod path;
mod query;
mod url;

pub use domain::{Domain, MAX_DOMAIN};
pub use email::{Email, MAX_EMAIL};
pub use error::ParseError;
pub use url::{MAX_URL, SHORTENERS, Url};
