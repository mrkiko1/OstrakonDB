use crate::label::labelled;

labelled! {
    /// What a staff member may do in the review console.
    pub enum StaffRole in "staff_role" {
        Reviewer = "reviewer",
        Admin = "admin",
    }
}
