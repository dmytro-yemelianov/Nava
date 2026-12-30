//! The lines of the comfort rules (`mechanics.toml`, `[comfort]`). The original has none of them.

use nethacked_types::Locale;

use crate::Messages;

impl Messages {
    /// A journey that would take no step.
    pub fn no_way_there(locale: Locale) -> &'static str {
        match locale {
            Locale::En => "You know of no way there.",
            Locale::Uk => "Ви не знаєте туди дороги.",
        }
    }

    /// The command `explore` in the help of the keys.
    pub fn explore_help(locale: Locale) -> &'static str {
        match locale {
            Locale::En => "walk to what you have not seen (explore)",
            Locale::Uk => "іти туди, чого ще не бачили (досліджувати)",
        }
    }

    /// The command `explore` in a game whose rules have it not.
    pub fn no_explore_in_these_rules(locale: Locale) -> &'static str {
        match locale {
            Locale::En => "These rules have no command to explore.",
            Locale::Uk => "У цих правилах немає команди «досліджувати».",
        }
    }

    /// The hero is blind, confused, held or the like.
    pub fn no_state_to_explore(locale: Locale) -> &'static str {
        match locale {
            Locale::En => "You are in no state to explore.",
            Locale::Uk => "У такому стані ви не можете досліджувати.",
        }
    }

    /// Whom she sees: `who`, with commas between.
    pub fn explore_sees(who: &str, locale: Locale) -> String {
        match locale {
            Locale::En => format!("In sight: {who}."),
            Locale::Uk => format!("Видно: {who}."),
        }
    }

    /// The things and places she has come to know: `what`, with commas between.
    pub fn explore_finds(what: &str, locale: Locale) -> String {
        match locale {
            Locale::En => format!("Found: {what}."),
            Locale::Uk => format!("Знайдено: {what}."),
        }
    }

    /// Nothing is left that she can walk to; `door`: but for a closed door she stands at.
    pub fn nothing_to_explore(door: bool, locale: Locale) -> &'static str {
        match (locale, door) {
            (Locale::En, false) => "There is nothing left here that you can walk to and explore.",
            (Locale::En, true) => "Only what is behind closed doors is left. One is beside you.",
            (Locale::Uk, false) => "Тут більше немає куди піти досліджувати.",
            (Locale::Uk, true) => "Лишилося тільки те, що за зачиненими дверима. Одні поруч.",
        }
    }
}
