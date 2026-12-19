/// Why a domain, URL or email address was refused. The messages are safe to show to whoever sent it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ParseError {
    #[error("Nothing was entered.")]
    Empty,
    #[error("This is too long. It can be up to {max} bytes.")]
    TooLong { max: usize },
    #[error("This contains control characters such as line breaks. Remove them and try again.")]
    ControlCharacter,
    #[error("This is not a valid domain name.")]
    InvalidDomain,
    #[error("This is an IP address. Only domain names can be listed.")]
    IpAddress,
    #[error("This is a public suffix such as com or github.io, or one we do not know. Enter the domain under it.")]
    NoRegistrableDomain,
    #[error("This is not a valid link.")]
    InvalidUrl,
    #[error("Only http and https links can be listed.")]
    Scheme,
    #[error("Discord attachment links carry channel IDs, so they are never listed. Send the image instead.")]
    DiscordAttachment,
    #[error("This is not a valid email address.")]
    InvalidEmail,
}
