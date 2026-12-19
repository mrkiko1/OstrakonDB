//! URL paths: one spelling per path, and the signs of personal data in one.

use std::fmt::Write;

/// Shortest digit run treated as a Discord ID: snowflakes have had 17 digits since 2016.
const SNOWFLAKE_DIGITS: usize = 17;
/// Shortest segment treated as a token.
const TOKEN_LEN: usize = 24;

/// The path with escapes of unreserved characters decoded (`%7E` is `~`) and every other escape
/// in upper case (`%2f` is `%2F`), so equal paths are equal strings. Case is kept: paths are case
/// sensitive. An empty path is `/`.
pub(super) fn canonical(path: &str) -> String {
    let bytes = path.as_bytes();
    let mut out = String::with_capacity(path.len().max(1));
    let mut i = 0;
    while i < bytes.len() {
        let escape = (bytes[i] == b'%').then(|| bytes.get(i + 1..i + 3)).flatten().and_then(hex_byte);
        match escape {
            Some(b) if is_unreserved(b) => out.push(char::from(b)),
            Some(b) => {
                let _ = write!(out, "%{b:02X}"); // writing to a String cannot fail
            }
            None => {
                let ch = path[i..].chars().next().unwrap_or_default();
                out.push(ch);
                i += ch.len_utf8();
                continue;
            }
        }
        i += 3;
    }
    if out.is_empty() {
        out.push('/');
    }
    out
}

fn hex_byte(pair: &[u8]) -> Option<u8> {
    let digit = |c: u8| char::from(c).to_digit(16);
    u8::try_from(digit(pair[0])? << 4 | digit(pair[1])?).ok()
}

const fn is_unreserved(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~')
}

/// A run of at least 17 digits, like a user, server or channel ID.
pub(super) fn has_snowflake(segment: &str) -> bool {
    segment.split(|c: char| !c.is_ascii_digit()).any(|run| run.len() >= SNOWFLAKE_DIGITS)
}

/// A long run of letters, digits, `-` and `_` mixing letters and digits, like an API key or a
/// session token.
pub(super) fn is_token(segment: &str) -> bool {
    segment.len() >= TOKEN_LEN
        && segment.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        && segment.bytes().any(|b| b.is_ascii_digit())
        && segment.bytes().any(|b| b.is_ascii_alphabetic())
}
