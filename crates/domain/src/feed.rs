use crate::label::labelled;

labelled! {
    /// One line of the changes feed.
    pub enum ChangeOp in "change_op" {
        Upsert = "upsert",
        Remove = "remove",
    }
}
