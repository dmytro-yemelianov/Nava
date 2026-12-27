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

    /// C `doset`'s getlin for the `fruit` option.
    // C: options.c doset_simple_menu
    pub fn chooser_fruit_prompt(locale: Locale) -> &'static str {
        match locale {
            Locale::En => "Set fruit to what?",
            Locale::Uk => "Який плід вам до вподоби?",
        }
    }
}
