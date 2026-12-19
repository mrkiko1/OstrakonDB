use std::fmt;

use super::{Domain, ParseError, input, path, query};

/// Longest link accepted, the limit most browsers and servers keep to.
pub const MAX_URL: usize = 2048;

/// Hosts that serve Discord attachments, whose paths carry channel and message IDs.
const DISCORD_CDNS: [&str; 3] = ["cdn.discordapp.com", "media.discordapp.net", "cdn.discord.com"];
const DISCORD_ATTACHMENTS: [&str; 2] = ["/attachments/", "/ephemeral-attachments/"];
/// Link shorteners whose redirects are followed to see where a link leads. Only these are ever
/// requested: nothing else a stranger sends is.
pub const SHORTENERS: [&str; 16] = [
    "bit.ly",
    "bitly.com",
    "buff.ly",
    "cutt.ly",
    "goo.su",
    "is.gd",
    "j.mp",
    "ow.ly",
    "rb.gy",
    "rebrand.ly",
    "shorturl.at",
    "t.co",
    "t.ly",
    "tiny.cc",
    "tinyurl.com",
    "v.gd",
];

/// An http or https link reduced to what identifies the page: host, port when not the default, and
/// path. Scheme, login, query and fragment are dropped, so `http://` and `https://` copies of a link
/// are one entry. Written as `example.com/login` or `example.com:8080/a`. On a shared host the query
/// can be the page itself, so there the entry keeps it, without tracking parameters.
#[derive(Clone)]
pub struct Url {
    value: String,
    host: Domain,
    query: Option<String>,
    /// The link as parsed, scheme and query included, for following a shortener.
    original: String,
}

impl Url {
    pub fn parse(input: &str) -> Result<Self, ParseError> {
        let s = input::clean(input, MAX_URL)?;
        let url = url::Url::parse(s).map_err(|_| ParseError::InvalidUrl)?;
        if !matches!(url.scheme(), "http" | "https") {
            return Err(ParseError::Scheme);
        }
        let host = match url.host() {
            Some(url::Host::Domain(d)) => Domain::parse(d)?,
            Some(url::Host::Ipv4(_) | url::Host::Ipv6(_)) => return Err(ParseError::IpAddress),
            None => return Err(ParseError::InvalidUrl),
        };
        let path = path::canonical(url.path());
        if DISCORD_CDNS.contains(&host.as_str()) && DISCORD_ATTACHMENTS.iter().any(|p| path.starts_with(p)) {
            return Err(ParseError::DiscordAttachment);
        }
        let value = match url.port() {
            Some(port) => format!("{host}:{port}{path}"),
            None => format!("{host}{path}"),
        };
        if value.len() > MAX_URL {
            return Err(ParseError::TooLong { max: MAX_URL });
        }
        let query = query::cleaned(url.query()).filter(|q| value.len() + 1 + q.len() <= MAX_URL);
        Ok(Self { value, host, query, original: url.into() })
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.value
    }

    #[must_use]
    pub const fn host(&self) -> &Domain {
        &self.host
    }

    /// The stored form that keeps the query, for a link on a shared host.
    #[must_use]
    pub fn keeping_query(mut self) -> Self {
        if let Some(query) = self.query.take() {
            self.value = format!("{}?{query}", self.value);
        }
        self
    }

    /// Every spelling a listing of this link could be stored as, most specific first.
    #[must_use]
    pub fn lookup_keys(&self) -> Vec<String> {
        let with_query = self.query.as_ref().map(|q| format!("{}?{q}", self.value));
        with_query.into_iter().chain([self.value.clone()]).collect()
    }

    /// Whether this is a short link on a known shortener, which leads somewhere else.
    #[must_use]
    pub fn is_shortened(&self) -> bool {
        SHORTENERS.contains(&self.host.as_str()) && !self.value.ends_with('/')
    }

    /// The whole link as it was given, normalized by the URL standard.
    #[must_use]
    pub fn original(&self) -> &str {
        &self.original
    }

    /// Whether the stored form, a kept query included, holds something that looks like a Discord ID or a secret token. A
    /// reviewer checks these before publishing, since the link may point at a person.
    #[must_use]
    pub fn needs_care(&self) -> bool {
        self.value.split(['/', '?', '&', '=']).skip(1).any(|part| path::has_snowflake(part) || path::is_token(part))
    }
}

/// Two links are one when they are stored and looked up alike, however they were written.
impl PartialEq for Url {
    fn eq(&self, other: &Self) -> bool {
        (&self.value, &self.query) == (&other.value, &other.query)
    }
}

impl Eq for Url {}

impl std::hash::Hash for Url {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        (&self.value, &self.query).hash(state);
    }
}

impl fmt::Display for Url {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.value)
    }
}

impl fmt::Debug for Url {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Url({})", self.value)
    }
}
