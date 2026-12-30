//! A monster that digs or falls through a trap.

use super::*;

impl Messages {
    /// C `use_defensive` (muse.c:944, 956): `hole`, or else a pit.
    pub fn mon_has_dug(mon: &MonsterView, hole: bool, surface: &str, locale: Locale) -> String {
        let who = monnam_cap(mon, locale);
        match (locale, hole) {
            (Locale::En, false) => format!("{who} has made a pit in the {surface}."),
            (Locale::En, true) => format!("{who} has made a hole in the {surface}."),
            (Locale::Uk, false) => format!("{who} викопує тут яму."),
            (Locale::Uk, true) => format!("{who} пробиває тут діру."),
        }
    }

    /// C `use_defensive` (muse.c:958).
    pub fn mon_goes_through(mon: &MonsterView, dives: bool, locale: Locale) -> String {
        let who = monnam_cap(mon, locale);
        match (locale, dives) {
            (Locale::En, true) => format!("{who} dives through..."),
            (Locale::En, false) => format!("{who} falls through..."),
            (Locale::Uk, true) => format!("{who} пірнає крізь неї..."),
            (Locale::Uk, false) => format!("{who} провалюється..."),
        }
    }

    /// C `use_defensive` (muse.c:962): the rest of `You_hear`.
    pub fn hear_crash_through(you: &str, surface: &str, locale: Locale) -> String {
        match locale {
            Locale::En => format!("{you} something crash through the {surface}."),
            Locale::Uk => format!("{you}, як щось провалюється вниз."),
        }
    }
}
