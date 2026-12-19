//! Names dressed up as a brand's: Cyrillic letters, digits for letters, `rn` for `m`. Each name is
//! reduced to its UTS #39 skeleton and compared to the brands'.

use unicode_security::skeleton;

use crate::Domain;

/// Names scams imitate, the longest first so the most exact one is reported.
pub(crate) const BRANDS: [&str; 6] = ["steamcommunity", "steampowered", "discord", "keroku", "steam", "nitro"];

/// A name with every look-alike character replaced by one stand-in.
pub(crate) fn fold(name: &str) -> String {
    let plain: String = name
        .chars()
        .filter(|c| *c != '-' && *c != '_')
        .map(|c| match c {
            '0' => 'o',
            '1' => 'l',
            '3' => 'e',
            '4' => 'a',
            '5' => 's',
            c => c,
        })
        .collect();
    // the standard keeps `i` and `l` apart, but `dlscord` is read as `discord`
    skeleton(&plain).flat_map(char::to_lowercase).map(|c| if c == 'i' { 'l' } else { c }).collect()
}

/// The brand a domain is disguised as: it reads like the brand but is not spelled like it. A name
/// that spells the brand out is not reported, since plenty of honest names do. Advisory only.
#[must_use]
pub fn lookalike(domain: &Domain) -> Option<&'static str> {
    let shown = domain.to_unicode();
    let labels: Vec<&str> = shown.split('.').collect();
    // the last label is the public suffix's end, never the disguise
    let names = &labels[..labels.len().saturating_sub(1)];
    BRANDS.into_iter().find(|brand| {
        let target = fold(brand);
        names.iter().any(|label| !label.replace('-', "").contains(brand) && fold(label).contains(&target))
    })
}
