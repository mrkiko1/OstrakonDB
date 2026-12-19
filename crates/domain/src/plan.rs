use crate::label::labelled;

labelled! {
    /// What an account pays for. Partner comes from an active Polar subscription or an admin's grant.
    pub enum Plan in "plan" {
        Free = "free",
        Partner = "partner",
    }
}

/// How much an account may look up. Limits count per account, never per key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct Limits {
    pub per_second: u32,
    pub per_minute: u32,
    pub per_month: u64,
    /// Items in one batch lookup. A batch counts once against the second and minute, and once per
    /// item against the month.
    pub per_batch: u32,
    /// Whether the push stream is open to it.
    pub stream: bool,
}

impl Plan {
    #[must_use]
    pub const fn limits(self) -> Limits {
        match self {
            Self::Free => Limits { per_second: 5, per_minute: 120, per_month: 300_000, per_batch: 50, stream: false },
            Self::Partner => {
                Limits { per_second: 50, per_minute: 2_000, per_month: 10_000_000, per_batch: 500, stream: true }
            }
        }
    }
}
