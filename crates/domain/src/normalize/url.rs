use std::fmt;

use super::{Domain, ParseError, input, path};

/// Longest link accepted, the limit most browsers and servers keep to.
pub const MAX_URL: usize = 2048;

/// Hosts that serve Discord attachments, whose paths carry channel and message IDs.
const DISCORD_CDNS: [&str; 3] = ["cdn.discordapp.com", "media.discordapp.net", "cdn.discord.com"];
const DISCORD_ATTACHMENTS: [&str; 2] = ["/attachments/", "/ephemeral-attachments/"];

/// An http or https link reduced to what identifies the page: host, port when not the default, and
/// path. Scheme, login, query and fragment are dropped, so `http://` and `https://` copies of a link
/// are one entry. Written as `example.com/login` or `example.com:8080/a`.
#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Url {
    value: String,
    host: Domain,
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
        Ok(Self { value, host })
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.value
    }

    #[must_use]
    pub const fn host(&self) -> &Domain {
        &self.host
    }

    /// Whether the path holds something that looks like a Discord ID or a secret token. A reviewer
    /// checks these before publishing, since the link may point at a person.
    #[must_use]
    pub fn needs_care(&self) -> bool {
        self.value.split('/').skip(1).any(|segment| path::has_snowflake(segment) || path::is_token(segment))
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
