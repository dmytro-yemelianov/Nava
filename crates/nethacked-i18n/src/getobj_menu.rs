//! The words of the list `force_invmenu` opens at once for an item prompt
//! (C invent.c getobj, display_pickinv, getobj_hands_txt).

use nethacked_types::Locale;

use crate::body_parts::body_part_uk;
use crate::imagined::Case;
use crate::Messages;

impl Messages {
    /// C `add_menu_heading(win, "Special")`.
    pub fn special_heading(locale: Locale) -> &'static str {
        match locale {
            Locale::En => "Special",
            Locale::Uk => "Особливе",
        }
    }

    /// C `add_menu_heading(win, "Miscellaneous")`, over the hands' row.
    pub fn miscellaneous_heading(locale: Locale) -> &'static str {
        match locale {
            Locale::En => "Miscellaneous",
            Locale::Uk => "Різне",
        }
    }

    /// The row that turns to the whole pack (`*`), else to what fits (`?`).
    pub fn list_row(everything: bool, locale: Locale) -> &'static str {
        match (everything, locale) {
            (true, Locale::En) => "(list everything)",
            (true, Locale::Uk) => "(показати все)",
            (false, Locale::En) => "(list likely candidates)",
            (false, Locale::Uk) => "(показати те, що підходить)",
        }
    }

    /// C `getobj_hands_txt` of the verb `word`; `part` is C's word of
    /// `body_part(HAND)`, or of the fingertip to write with.
    pub fn hands_row(word: &str, part: &str, hand: HandState, locale: Locale) -> String {
        let en = locale == Locale::En;
        if word == "ready" {
            let none = match (hand.quiver_empty, en) {
                (false, _) => "",
                (true, true) => " (nothing readied)",
                (true, false) => " (нічого не приготовано)",
            };
            let quiver = if en {
                "empty quiver"
            } else {
                "порожній сагайдак"
            };
            return format!("{quiver}{none}");
        }
        let plural = !matches!(word, "write with");
        let part = match (locale, body_part_uk(part)) {
            (Locale::Uk, Some(form)) if plural => form.plural(Case::Nominative).to_string(),
            (Locale::Uk, Some(form)) => form.singular(Case::Nominative).to_string(),
            _ if plural => crate::grammar::makeplural(part),
            _ => part.to_string(),
        };
        if word != "wield" {
            return match en {
                true => format!("your {part}"),
                false => format!("ваші {part}"),
            };
        }
        let wielded = match (hand.wielded_nothing, en) {
            (false, _) => "",
            (true, true) => " (wielded)",
            (true, false) => " (у руках)",
        };
        match (hand.gloved, en) {
            (true, true) => format!("your gloved {part}{wielded}"),
            (true, false) => format!("ваші {part} в рукавицях{wielded}"),
            (false, true) => format!("your bare {part}{wielded}"),
            (false, false) => format!("ваші голі {part}{wielded}"),
        }
    }
}

/// What [`Messages::hands_row`] looks at.
#[derive(Debug, Clone, Copy, Default)]
pub struct HandState {
    /// C `uarmg`.
    pub gloved: bool,
    /// C `!uwep`.
    pub wielded_nothing: bool,
    /// C `!uquiver`.
    pub quiver_empty: bool,
}

impl Messages {
    /// C `yn_function_menu`'s row of the key `key` of `choices` (cmd.c:5483).
    pub fn yn_row(choices: &str, key: char, locale: Locale) -> &'static str {
        let (en, uk) = match (choices, key) {
            ("rl", 'r') => ("Right", "Права"),
            ("rl", 'l') => ("Left", "Ліва"),
            ("hsq", 'h') => ("Hide", "Сховатися"),
            ("hsq", 's') => ("Spin a web", "Сплести павутину"),
            (_, 'y') => ("Yes", "Так"),
            (_, 'n') => ("No", "Ні"),
            (_, 'a') => ("All", "Усе"),
            _ => ("Quit", "Вийти"),
        };
        match locale {
            Locale::En => en,
            Locale::Uk => uk,
        }
    }
}
