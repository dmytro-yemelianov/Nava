//! The look at the hero's square after a pickup, the ground she walks onto, and the switch of
//! autopickup (C invent.c `look_here`, pickup.c `describe_decor`, options.c `dotogglepickup`).

use nethacked_types::Locale;

use crate::{an, capitalize_first, Messages, WaterPlace};

impl Messages {
    /// C `look_here` window title for several objects; `more` after she picked some.
    pub fn things_here(blind: bool, more: bool, locale: Locale) -> &'static str {
        match (locale, blind, more) {
            (Locale::En, false, false) => "Things that are here:",
            (Locale::En, false, true) => "Other things that are here:",
            (Locale::En, true, false) => "Things that you feel here:",
            (Locale::En, true, true) => "Other things that you feel here:",
            (Locale::Uk, false, false) => "Тут лежать такі речі:",
            (Locale::Uk, false, true) => "Тут лежать ще такі речі:",
            (Locale::Uk, true, false) => "Ось що ви тут намацуєте:",
            (Locale::Uk, true, true) => "Ось що ви тут ще намацуєте:",
        }
    }

    /// C `look_here` once the pile reaches `pile_limit`: `one` is a single object and no stack
    /// of them, `more` what is left after she picked some.
    pub fn objects_here(count: usize, one: bool, more: bool, locale: Locale) -> &'static str {
        match (locale, count, more) {
            (Locale::En, _, false) if one => "There is an object here.",
            (Locale::En, _, true) if one => "There is another object here.",
            (Locale::En, 2, false) => "There are two objects here.",
            (Locale::En, 2, true) => "There are two more objects here.",
            (Locale::En, 0..=4, false) => "There are a few objects here.",
            (Locale::En, 0..=4, true) => "There are a few more objects here.",
            (Locale::En, 5..=9, false) => "There are several objects here.",
            (Locale::En, 5..=9, true) => "There are several more objects here.",
            (Locale::En, _, false) => "There are many objects here.",
            (Locale::En, _, true) => "There are many more objects here.",
            (Locale::Uk, _, false) if one => "Тут лежить один предмет.",
            (Locale::Uk, _, true) if one => "Тут лежить ще один предмет.",
            (Locale::Uk, 2, false) => "Тут лежать два предмети.",
            (Locale::Uk, 2, true) => "Тут лежать ще два предмети.",
            (Locale::Uk, 0..=4, false) => "Тут лежить кілька предметів.",
            (Locale::Uk, 0..=4, true) => "Тут лежить ще кілька предметів.",
            (Locale::Uk, 5..=9, false) => "Тут лежить чимало предметів.",
            (Locale::Uk, 5..=9, true) => "Тут лежить ще чимало предметів.",
            (Locale::Uk, _, false) => "Тут лежить безліч предметів.",
            (Locale::Uk, _, true) => "Тут лежить ще безліч предметів.",
        }
    }

    /// C `describe_decor`: "There is %s here.", or "%s." without `verbose`; `bare` is C's
    /// swamp and ice, which take no article.
    pub fn decor_here(what: &str, bare: bool, verbose: bool, locale: Locale) -> String {
        let named = match locale {
            Locale::En if !bare => an(what),
            _ => what.to_string(),
        };
        match (verbose, locale) {
            (true, Locale::En) => format!("There is {named} here."),
            (true, Locale::Uk) => format!("Тут є {named}."),
            (false, _) => format!("{}.", capitalize_first(&named)),
        }
    }

    /// C `dotogglepickup`: `on` is the class symbols it takes, all when empty, and how many
    /// exceptions there are.
    pub fn autopickup_toggled(on: Option<(&str, usize)>, locale: Locale) -> String {
        match (locale, on) {
            (Locale::En, None) => "Autopickup: OFF.".into(),
            (Locale::Uk, None) => "Автопідбирання: ВИМКНЕНО.".into(),
            (Locale::En, Some((types, apes))) => {
                let types = if types.is_empty() { "all" } else { types };
                let but = match apes {
                    0 => "",
                    1 => ", with one exception",
                    _ => ", with some exceptions",
                };
                format!("Autopickup: ON, for {types} objects{but}.")
            }
            (Locale::Uk, Some((types, apes))) => {
                let what = match types.is_empty() {
                    true => "усіх предметів".to_string(),
                    false => format!("предметів {types}"),
                };
                let but = match apes {
                    0 => "",
                    1 => ", з одним винятком",
                    _ => ", з кількома винятками",
                };
                format!("Автопідбирання: УВІМКНЕНО, для {what}{but}.")
            }
        }
    }
}

impl WaterPlace {
    /// C's name as the subject of a sentence.
    pub fn nom(self, locale: Locale) -> String {
        match locale {
            Locale::En => self.en().into_owned(),
            Locale::Uk => self.nom_uk().into_owned(),
        }
    }
}
