//! What the bill adds to an altered item and to its name.

use super::*;

impl Messages {
    /// C `costly_alteration` (mkobj.c:806), verbalized: "You drain my wand,
    /// you pay for it!"; `those` and `them` by the quantity.
    pub fn alter_carried_pay(alter_type: usize, many: bool, name: &str, locale: Locale) -> String {
        let verb = alteration_verb(alter_type, locale);
        match (locale, many) {
            (Locale::En, false) => format!("\"You {verb} that {name}, you pay for it!\""),
            (Locale::En, true) => format!("\"You {verb} those {name}, you pay for them!\""),
            (Locale::Uk, _) => format!(
                "\"Ви {verb} {name}, ви й платите!\"",
                name = crate::acc(name)
            ),
        }
    }

    /// C `costly_alteration` (mkobj.c:818), verbalized: "You drain that,
    /// you pay for it!"
    pub fn alter_floor_pay(alter_type: usize, many: bool, locale: Locale) -> String {
        let verb = alteration_verb(alter_type, locale);
        match (locale, many) {
            (Locale::En, false) => format!("\"You {verb} that, you pay for it!\""),
            (Locale::En, true) => format!("\"You {verb} those, you pay for them!\""),
            (Locale::Uk, _) => format!("\"Ви {verb} це, ви й платите!\""),
        }
    }

    /// C `doname_base` (objnam.c:1670): " (for sale, 5 zorkmids)" or, for a
    /// container's contents, " (contents, 5 zorkmids)".
    pub fn for_sale_suffix(contents: bool, price: i64, unit: &str, locale: Locale) -> String {
        let what = match (locale, contents) {
            (Locale::En, false) => "for sale",
            (Locale::En, true) => "contents",
            (Locale::Uk, false) => "на продаж",
            (Locale::Uk, true) => "вміст",
        };
        format!(" ({what}, {price} {unit})")
    }

    /// C `doname_base` (objnam.c:1674): " (no charge)".
    pub fn no_charge_suffix(locale: Locale) -> &'static str {
        match locale {
            Locale::En => " (no charge)",
            Locale::Uk => " (безкоштовно)",
        }
    }
}
