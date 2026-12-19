use crate::label::labelled;

labelled! {
    /// A Polar subscription's state, as Polar names it.
    pub enum SubscriptionStatus in "subscription_status" {
        Incomplete = "incomplete",
        IncompleteExpired = "incomplete_expired",
        Trialing = "trialing",
        Active = "active",
        PastDue = "past_due",
        Canceled = "canceled",
        Unpaid = "unpaid",
    }
}

labelled! {
    /// How often Partner is billed.
    pub enum Interval in "billing_interval" {
        Month = "month",
        Year = "year",
    }
}

impl SubscriptionStatus {
    /// Whether the subscription pays for Partner right now. A cancelled subscription stays active
    /// until its period ends; Polar reports it as active with `cancel_at_period_end` until then.
    #[must_use]
    pub const fn grants_partner(self) -> bool {
        matches!(self, Self::Active | Self::Trialing)
    }
}
