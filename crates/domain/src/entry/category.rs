use crate::label::labelled;

labelled! {
    /// What kind of scam an entry belongs to.
    pub enum Category in "category" {
        Casino = "casino",
        Crypto = "crypto",
        GiftPhishing = "gift-phishing",
        QrLogin = "qr-login",
        FakeStaff = "fake-staff",
        Investment = "investment",
        JobOffer = "job-offer",
        /// Domains and URLs only: images in this category are refused at intake.
        AdultBait = "adult-bait",
        Malware = "malware",
        Spam = "spam",
    }
}

impl Category {
    /// Whether an image may be filed under this category.
    #[must_use]
    pub const fn takes_images(self) -> bool {
        !matches!(self, Self::AdultBait)
    }
}
