use crate::label::labelled;

labelled! {
    /// What an import keeps from an outside list.
    pub enum ImportFilter in "import_filter" {
        /// Only lookalikes of Discord and Steam, for lists that cover every brand.
        DiscordSteam = "discord-steam",
        All = "all",
    }
}

/// Words a Discord or Steam lookalike carries in its registrable name, after common letter swaps.
const BRANDS: [&str; 5] = ["discord", "steam", "nitro", "dlscord", "stearn"];

impl ImportFilter {
    /// Whether an import keeps this registrable domain.
    #[must_use]
    pub fn keeps(self, registrable: &str) -> bool {
        match self {
            Self::All => true,
            Self::DiscordSteam => {
                let name = registrable.split('.').next().unwrap_or_default();
                let folded: String = name
                    .chars()
                    .filter(|c| *c != '-')
                    .map(|c| match c {
                        '0' => 'o',
                        '1' | '!' => 'i',
                        '3' => 'e',
                        '4' | '@' => 'a',
                        '5' => 's',
                        c => c,
                    })
                    .collect();
                BRANDS.iter().any(|brand| folded.contains(brand))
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
