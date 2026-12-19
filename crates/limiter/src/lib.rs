//! Rate limits, kept in this process's memory. Only one public process may run until this is moved
//! behind a shared store such as Redis; the interface stays the same. Every map is bounded in size
//! and forgets idle keys.

mod account;
mod keyed;

pub use account::{AccountLimiter, Limited, Verdict, Which};
pub use keyed::KeyedLimiter;
