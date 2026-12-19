//! Mail to account holders: confirmation and password reset links. In production it goes through
//! Resend; during development each mail is written to a folder, so links never reach a log.

mod message;
mod send;

pub use message::Mail;
pub use send::{MailError, Mailer};
