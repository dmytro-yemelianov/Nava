//! Texts of `?`, `&`, `V` and `^A` (C pager.c `dowhatdoes`, cmd.c `key2extcmddesc`,
//! `do_repeat`).

use nethacked_types::Locale;

use crate::Messages;

fn either(locale: Locale, en: &'static str, uk: &'static str) -> &'static str {
    match locale {
        Locale::En => en,
        Locale::Uk => uk,
    }
}

impl Messages {
    pub fn whatdoes_tip(locale: Locale) -> &'static str {
        either(
            locale,
            "Ask about '&' or '?' to get more info.",
            "Спитайте про '&' або '?', щоб дізнатися більше.",
        )
    }

    pub fn what_command(locale: Locale) -> &'static str {
        either(locale, "What command?", "Яка команда?")
    }

    /// `key` as C writes it, and its code.
    pub fn no_such_command(key: &str, code: u32, locale: Locale) -> String {
        match locale {
            Locale::En => {
                format!("No such command '{key}', char code {code} (0{code:03o} or 0x{code:02x}).")
            }
            Locale::Uk => {
                format!(
                    "Немає команди '{key}', код символу {code} (0{code:03o}, або 0x{code:02x})."
                )
            }
        }
    }

    pub fn pad_prefix(run: bool, locale: Locale) -> &'static str {
        match (locale, run) {
            (Locale::Uk, true) => "префікс «бігти»",
            (Locale::Uk, false) => "префікс «мчати»",
            (_, true) => "run prefix",
            (_, false) => "rush prefix",
        }
    }

    // C: cmd.c key2extcmddesc
    pub fn synonym_for_i(locale: Locale) -> &'static str {
        match locale {
            Locale::Uk => "те саме, що 'i'",
            _ => "synonym for 'i'",
        }
    }

    pub fn digit_key(locale: Locale) -> &'static str {
        either(
            locale,
            "start of, or continuation of, a count",
            "початок або продовження числа повторів",
        )
    }

    /// The key before the digits of a count under `number_pad`.
    // C: cmd.c misc_keys
    pub fn count_key(locale: Locale) -> &'static str {
        either(
            locale,
            "Prefix: for digits when preceding a command with a count",
            "Префікс: для цифр числа повторів перед командою",
        )
    }

    pub fn escape_key(locale: Locale) -> &'static str {
        either(
            locale,
            "cancel current prompt or pending prefix",
            "скасувати поточне запитання або набраний префікс",
        )
    }

    pub fn space_rests(locale: Locale) -> &'static str {
        either(
            locale,
            "rest one move via 'rest_on_space' option",
            "перечекати один хід (опція 'rest_on_space')",
        )
    }

    /// The two uses of the `m` prefix, a line each.
    pub fn menu_prefix(locale: Locale) -> &'static str {
        either(
            locale,
            "movement prefix: move without autopickup and without attacking\n\
             non-movement prefix: request menu or modify command",
            "префікс руху: іти, не підбираючи речей і не нападаючи\n\
             префікс інших команд: попросити меню або змінити команду",
        )
    }

    pub fn nothing_to_repeat(locale: Locale) -> &'static str {
        either(
            locale,
            "There is no command available to repeat.",
            "Немає команди, яку можна повторити.",
        )
    }

    /// The far square of `#therecmdmenu`.
    pub fn click_where(locale: Locale) -> &'static str {
        either(
            locale,
            "Move cursor to desired location, then type ',' for left click, '.' for right:",
            "Наведіть курсор на потрібне місце, тоді ',' для лівої кнопки, '.' для правої:",
        )
    }

    /// The second line of this game's version.
    pub fn made_after_nethack(locale: Locale) -> &'static str {
        either(
            locale,
            concat!(
                "The rules, the data and the texts are those of NetHack ",
                nethacked_types::nethack_version!(),
                "."
            ),
            concat!(
                "Правила, дані й тексти взято з NetHack ",
                nethacked_types::nethack_version!(),
                "."
            ),
        )
    }
}
