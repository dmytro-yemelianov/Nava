//! The answers of `^` (C `pager.c` `doidtrap`).

use nethacked_types::Locale;

use crate::{an, t_explain, Messages};

/// What the hero had to do with a trap she knows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrapMaker {
    /// She did not make it.
    Nobody,
    Woven,
    Dug,
    Set,
}

impl Messages {
    /// "That is a trapped chest.", or door.
    // C: pager.c doidtrap
    pub fn that_is_trapped(chest: bool, locale: Locale) -> &'static str {
        match (locale, chest) {
            (Locale::En, true) => "That is a trapped chest.",
            (Locale::En, false) => "That is a trapped door.",
            (Locale::Uk, true) => "Це скриня з пасткою.",
            (Locale::Uk, false) => "Це двері з пасткою.",
        }
    }

    /// "That is a web woven by you."
    // C: pager.c doidtrap
    pub fn that_is_the_trap(name: &str, maker: TrapMaker, locale: Locale) -> String {
        let made = match (locale, maker) {
            (_, TrapMaker::Nobody) => "",
            (Locale::En, TrapMaker::Woven) => " woven by you",
            (Locale::En, TrapMaker::Dug) => " dug by you",
            (Locale::En, TrapMaker::Set) => " set by you",
            // the gender of the trap's name does not matter to this
            (Locale::Uk, _) => ", ваша робота",
        };
        match locale {
            Locale::En => format!("That is {}{made}.", an(name)),
            Locale::Uk => format!("Це {}{made}.", t_explain(name, locale)),
        }
    }

    /// "I can't see a trap there."
    // C: pager.c doidtrap
    pub fn no_trap_seen_there(locale: Locale) -> &'static str {
        match locale {
            Locale::En => "I can't see a trap there.",
            Locale::Uk => "Я не бачу там пастки.",
        }
    }
}
