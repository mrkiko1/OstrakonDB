use crate::label::labelled;
use crate::lookalike::{BRANDS, fold};

labelled! {
    /// What an import keeps from an outside list.
    pub enum ImportFilter in "import_filter" {
        /// Only lookalikes of Discord and Steam, for lists that cover every brand.
        DiscordSteam = "discord-steam",
        All = "all",
    }
}

impl ImportFilter {
    /// Whether an import keeps this registrable domain.
    #[must_use]
    pub fn keeps(self, registrable: &str) -> bool {
        match self {
            Self::All => true,
            Self::DiscordSteam => {
                let name = fold(registrable.split('.').next().unwrap_or_default());
                BRANDS.iter().filter(|brand| **brand != "keroku").any(|brand| name.contains(&fold(brand)))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ImportFilter;

    #[test]
    fn keeps_lookalikes_only() {
        for name in
            ["dlscord-gift.com", "steamcornmunity.ru", "d1scord-nitro.xyz", "free-nitro.gift", "st3am-trade.com"]
        {
            assert!(ImportFilter::DiscordSteam.keeps(name), "{name}");
        }
        for name in ["paypal-login.com", "bank.example.com"] {
            assert!(!ImportFilter::DiscordSteam.keeps(name), "{name}");
        }
        assert!(ImportFilter::All.keeps("paypal-login.com"));
    }
}
