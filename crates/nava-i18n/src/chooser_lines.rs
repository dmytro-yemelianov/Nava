//! The lines the frontends add to C's choice of a character.

use crate::{Locale, Messages};

impl Messages {
    /// The line under the choice's questions: the fruit she will have, and its key.
    pub fn chooser_fruit(fruit: &str, locale: Locale) -> String {
        match locale {
            Locale::En => format!("% - Fruit: {fruit}"),
            Locale::Uk => format!("% - Плід: {fruit}"),
        }
    }

    /// The start's line of the explore mode (C's `-X`), and its key.
    pub fn chooser_explore(on: bool, locale: Locale) -> String {
        match locale {
            Locale::En => format!("! - Explore mode: {}", if on { "on" } else { "off" }),
            Locale::Uk => format!(
                "! - Режим дослідження: {}",
                if on {
                    "увімкнено"
                } else {
                    "вимкнено"
                }
            ),
        }
    }

    /// The start's line that opens the list of scores.
    pub fn chooser_scores(locale: Locale) -> &'static str {
        match locale {
            Locale::En => "# - High scores",
            Locale::Uk => "# - Таблиця рекордів",
        }
    }

    /// The start's line that opens the handbook.
    pub fn chooser_handbook(locale: Locale) -> &'static str {
        match locale {
            Locale::En => "F2 - Handbook (spoilers)",
            Locale::Uk => "F2 - Довідник (розкриває таємниці гри)",
        }
    }

    /// What a field of a calculator takes.
    pub fn number_from_to(min: i64, max: i64, locale: Locale) -> String {
        match locale {
            Locale::En => format!("A number from {min} to {max} is needed here."),
            Locale::Uk => format!("Тут потрібне число від {min} до {max}."),
        }
    }

    /// C `doset`'s getlin for the `fruit` option.
    // C: options.c doset_simple_menu
    pub fn chooser_fruit_prompt(locale: Locale) -> &'static str {
        match locale {
            Locale::En => "Set fruit to what?",
            Locale::Uk => "Який плід вам до вподоби?",
        }
    }

    /// The question of the hero's name.
    // C: wintty.c tty_askname
    pub fn who_are_you(locale: Locale) -> &'static str {
        match locale {
            Locale::En => "Who are you? ",
            Locale::Uk => "Хто ви? ",
        }
    }

    /// The line over the question when it is asked again.
    // C: wintty.c tty_askname
    pub fn enter_a_name(locale: Locale) -> &'static str {
        match locale {
            Locale::En => "Enter a name for your character...",
            Locale::Uk => "Введіть ім'я свого персонажа...",
        }
    }
}
