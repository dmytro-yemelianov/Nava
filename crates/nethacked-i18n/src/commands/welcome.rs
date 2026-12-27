//! What a restored game greets the hero with (C allmain.c `welcome`).

use crate::{DeadInside, Locale, Messages};

impl Messages {
    /// C `allmain.c welcome(FALSE)`: "%s %s, the%s, welcome back to NetHack!"
    /// with the race word and the role name.
    pub fn welcome_back(hello: &str, name: &str, race: &str, role: &str, locale: Locale) -> String {
        match locale {
            Locale::En => format!("{hello} {name}, the {race} {role}, welcome back to NetHack!"),
            Locale::Uk => format!("{hello}, {name} — {role} ({race})! З поверненням до NetHack!"),
        }
    }

    /// C `welcome` (allmain.c:865), to a hero who dies with her present form:
    /// "You're back, but you still feel dead inside."
    pub fn back_but_dead_inside(how: DeadInside, locale: Locale) -> String {
        let feel = match locale {
            Locale::En => "You're back, but you still feel",
            Locale::Uk => "Ви повернулися, але досі відчуваєте",
        };
        Messages::dead_inside(feel, how, locale)
    }

    /// C `welcome` (allmain.c:870), to a hallucinating hero before the greeting.
    pub fn filmed_undead_audience(locale: Locale) -> &'static str {
        match locale {
            Locale::En => "NetHack is filmed in front of an undead studio audience.",
            Locale::Uk => "NetHack знімають у студії перед глядачами-нежиттю.",
        }
    }
}
