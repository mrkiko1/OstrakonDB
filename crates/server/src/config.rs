//! Configuration comes from the environment. Secrets are never values in it, only paths to files,
//! so they stay out of process listings and crash reports. `.env.example` lists every key.

use std::net::SocketAddr;
use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("{0} is not set")]
    Missing(&'static str),
    #[error("{0} is not valid: {1}")]
    Invalid(&'static str, String),
    #[error("{0} names a file that cannot be read: {1}")]
    File(&'static str, std::io::Error),
}

pub fn required(key: &'static str) -> Result<String, ConfigError> {
    std::env::var(key)
        .map_err(|_| ConfigError::Missing(key))
        .map(|v| v.trim().to_owned())
        .and_then(|v| if v.is_empty() { Err(ConfigError::Missing(key)) } else { Ok(v) })
}

pub fn optional(key: &'static str) -> Option<String> {
    required(key).ok()
}

pub fn path(key: &'static str) -> Result<PathBuf, ConfigError> {
    required(key).map(PathBuf::from)
}

pub fn addr(key: &'static str, default: &str) -> Result<SocketAddr, ConfigError> {
    let value = optional(key).unwrap_or_else(|| default.to_owned());
    value.parse().map_err(|_| ConfigError::Invalid(key, "expected an address like 127.0.0.1:8080".into()))
}

pub fn flag(key: &'static str) -> Result<bool, ConfigError> {
    match optional(key).as_deref() {
        None | Some("false" | "0") => Ok(false),
        Some("true" | "1") => Ok(true),
        Some(_) => Err(ConfigError::Invalid(key, "expected true or false".into())),
    }
}

pub fn number(key: &'static str, default: u32, max: u32) -> Result<u32, ConfigError> {
    let Some(value) = optional(key) else { return Ok(default) };
    match value.parse::<u32>() {
        Ok(n) if (1..=max).contains(&n) => Ok(n),
        _ => Err(ConfigError::Invalid(key, format!("expected a number from 1 to {max}"))),
    }
}

/// The trimmed contents of the file a key points at.
pub fn secret_file(key: &'static str) -> Result<String, ConfigError> {
    let path = path(key)?;
    std::fs::read_to_string(&path).map(|s| s.trim().to_owned()).map_err(|e| ConfigError::File(key, e))
}

/// An origin: scheme, host and port, nothing after.
pub fn origin(key: &'static str) -> Result<String, ConfigError> {
    let value = required(key)?;
    let url = reqwest::Url::parse(&value).map_err(|e| ConfigError::Invalid(key, e.to_string()))?;
    let bare = url.path() == "/" && url.query().is_none() && url.fragment().is_none() && !value.ends_with('/');
    if !matches!(url.scheme(), "http" | "https") || !bare {
        return Err(ConfigError::Invalid(
            key,
            "expected an origin like https://ostrakondb.com, with no path or trailing slash".into(),
        ));
    }
    Ok(value)
}
