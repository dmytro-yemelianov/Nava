//! The lines of the permanent inventory window and of a cursor's opening.

use crate::{Locale, Messages};

impl Messages {
    /// What an empty window says.
    // C: wintty.c ttyinv_render
    pub fn standing_empty(used: bool, only_gold: bool, locale: Locale) -> &'static str {
        match (locale, used, only_gold) {
            (Locale::Uk, true, _) => "нічого не вжито",
            (Locale::Uk, false, true) => "лише золото",
            (Locale::Uk, false, false) => "порожньо",
            (_, true, _) => "no items are in use",
            (_, false, true) => "only gold",
            (_, false, false) => "empty",
        }
    }

    // C: wintty.c ttyinv_create_window
    pub fn standing_refused(locale: Locale) -> &'static str {
        match locale {
            Locale::Uk => "Не вдалося ввімкнути постійне вікно речей (perm_invent).",
            _ => "tty perm_invent could not be enabled.",
        }
    }

    // C: wintty.c ttyinv_create_window
    pub fn standing_needs(needs: &str, yours: &str, locale: Locale) -> String {
        match locale {
            Locale::Uk => {
                format!("Для perm_invent потрібен термінал щонайменше {needs}; ваш — {yours}.")
            }
            _ => format!(
                "tty perm_invent needs a terminal that is at least {needs}; yours is {yours}."
            ),
        }
    }

    // C: getpos.c getpos, the key being '?'
    pub fn cursor_instructions(locale: Locale) -> &'static str {
        match locale {
            Locale::Uk => "(Вказівки: '?')",
            _ => "(For instructions type a '?')",
        }
    }

    // C: invent.c doperminv
    pub fn standing_not_enabled(locale: Locale) -> &'static str {
        match locale {
            Locale::Uk => "Постійне вікно речей (опція 'perm_invent') зараз не ввімкнене.",
            _ => "Persistent inventory ('perm_invent' option) is not presently enabled.",
        }
    }

    // C: invent.c doperminv
    pub fn standing_is_empty(locale: Locale) -> &'static str {
        match locale {
            Locale::Uk => "Постійне вікно речей порожнє.",
            _ => "Persistent inventory display is empty.",
        }
    }
}
