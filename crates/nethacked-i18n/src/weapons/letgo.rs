//! What does not leave the hero's hands (C do.c `canletgo`).

use nethacked_types::Locale;

use crate::Messages;

impl Messages {
    /// C `canletgo` (do.c), of a cursed loadstone; `part`: of some of the
    /// stack.
    pub fn cannot_leave_stone(verb: &str, part: bool, many: bool, locale: Locale) -> String {
        match locale {
            Locale::En => {
                let any = if part { " any of" } else { "" };
                let s = if many { "s" } else { "" };
                format!("For some reason, you cannot {verb}{any} the stone{s}!")
            }
            Locale::Uk if many => "Чомусь ви не можете позбутися цих каменів!".into(),
            Locale::Uk => "Чомусь ви не можете позбутися цього каменя!".into(),
        }
    }

    /// C `better_not_try_to_drop_that` (do.c), of a corpse that petrifies bare hands.
    pub fn drop_unprotected(pmname: &str, hand: &str, locale: Locale) -> String {
        match locale {
            Locale::En => format!("Drop the {pmname} corpse without {hand} protection on?"),
            Locale::Uk => format!(
                "Викинути {} голими руками?",
                crate::acc(crate::objnam::corpse_of_uk(&crate::t_monster(
                    pmname, locale
                )))
            ),
        }
    }

    /// C `doddrop` (do.c).
    pub fn nothing_to_drop(locale: Locale) -> &'static str {
        match locale {
            Locale::En => "You have nothing to drop.",
            Locale::Uk => "Вам нема чого викидати.",
        }
    }

    /// C `menu_drop` (do.c): the titles of its menus, of `kinds` or of things.
    pub fn drop_what(kinds: bool, locale: Locale) -> &'static str {
        match (locale, kinds) {
            (Locale::En, true) => "Drop what type of items?",
            (Locale::En, false) => "What would you like to drop?",
            (Locale::Uk, true) => "Речі якого виду викинути?",
            (Locale::Uk, false) => "Що ви хочете викинути?",
        }
    }
}
