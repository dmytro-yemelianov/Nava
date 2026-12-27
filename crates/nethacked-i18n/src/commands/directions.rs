//! The words of C `getdir` for a key that is no direction, and of its help window.

use crate::{Locale, Messages};

impl Messages {
    /// `key` as C's `visctrl` shows it.
    // C: cmd.c rhack
    pub fn unknown_command(key: &str, locale: Locale) -> String {
        match locale {
            Locale::En => format!("Unknown command '{key}'."),
            Locale::Uk => format!("Невідома команда '{key}'."),
        }
    }

    // C: cmd.c getdir
    pub fn strange_direction(locale: Locale) -> &'static str {
        match locale {
            Locale::En => "What a strange direction!",
            Locale::Uk => "Який дивний напрямок!",
        }
    }

    /// Its call of `help_dir`, with the name of the option before it.
    // C: cmd.c getdir, help_dir
    pub fn invalid_direction_key(locale: Locale) -> &'static str {
        match locale {
            Locale::En => "cmdassist: Invalid direction key!",
            Locale::Uk => "cmdassist: така клавіша не є напрямком!",
        }
    }

    /// Did she mean the control key? `ctrl` is its letter, `plain`: the Guidebook tells of it.
    // C: cmd.c help_dir
    pub fn trying_to_use_ctrl(ctrl: char, plain: bool, locale: Locale) -> String {
        match (locale, plain) {
            (Locale::En, true) => {
                format!("Are you trying to use ^{ctrl} as specified in the Guidebook?")
            }
            (Locale::En, false) => format!("Are you trying to use ^{ctrl}?"),
            (Locale::Uk, true) => format!("Хочете ^{ctrl}, як написано в посібнику?"),
            (Locale::Uk, false) => format!("Хочете ^{ctrl}?"),
        }
    }

    // C: cmd.c help_dir
    pub fn hold_down_ctrl(ctrl: char, locale: Locale) -> [String; 2] {
        match locale {
            Locale::En => [
                "To use that command, hold down the <Ctrl> key as a shift".into(),
                format!("and press the <{ctrl}> key."),
            ],
            Locale::Uk => [
                "Для цієї команди тримайте клавішу <Ctrl>".into(),
                format!("і натисніть <{ctrl}>."),
            ],
        }
    }

    // C: cmd.c help_dir
    pub fn valid_direction_keys(nodiag: bool, locale: Locale) -> &'static str {
        match (locale, nodiag) {
            (Locale::En, false) => "Valid direction keys are:",
            (Locale::En, true) => "Valid direction keys in your current form are:",
            (Locale::Uk, false) => "Клавіші напрямків:",
            (Locale::Uk, true) => "Клавіші напрямків у вашій подобі:",
        }
    }

    /// The keys up, down and at herself.
    // C: cmd.c help_dir
    pub fn direction_keys_beyond(locale: Locale) -> [&'static str; 3] {
        match locale {
            Locale::En => [
                "          <  up",
                "          >  down",
                "          .  direct at yourself",
            ],
            Locale::Uk => [
                "          <  угору",
                "          >  униз",
                "          .  на себе",
            ],
        }
    }

    // C: cmd.c help_dir
    pub fn suppress_with_cmdassist(locale: Locale) -> &'static str {
        match locale {
            Locale::En => "(Suppress this message with !cmdassist in config file.)",
            Locale::Uk => "(Щоб не бачити цього, вимкніть cmdassist у налаштуваннях.)",
        }
    }

    /// What the misc key does that is no command.
    // C: cmd.c misc_keys
    pub fn cancels_the_prompt(locale: Locale) -> &'static str {
        match locale {
            Locale::En => "cancel current prompt or pending prefix",
            Locale::Uk => "скасувати запитання або префікс",
        }
    }
}
