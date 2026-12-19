use crate::label::labelled;

labelled! {
    /// Who made a decision. Recorded on every decision so agent reviewers can be added later.
    pub enum ActorKind in "actor_kind" {
        Human = "human",
        Agent = "agent",
    }
}

labelled! {
    /// What a decision did to an entry.
    pub enum Verdict in "verdict" {
        Confirm = "confirm",
        Reject = "reject",
        /// The image copy was deleted unreviewed: explicit or illegal content.
        Purge = "purge",
        Revoke = "revoke",
    }
}
