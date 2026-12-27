//! Texts of the end-of-game pages:
//! the dungeon overview (`dungeon.c show_overview`), the
//! score list (`topten.c`) and the dumplog (`end.c dump_everything`).
//! Owned by the agent lane.

use crate::counts::uk_n;
use crate::{Locale, Messages};

impl Messages {
    /// C `topten`: the line above the list. `rank` is the new entry's
    /// place; `None` with `previous` is "didn't beat".
    pub fn topten_place(rank: i64, entrymax: i64, locale: Locale) -> String {
        match (rank <= 10, locale) {
            (true, Locale::En) => "You made the top ten list!".into(),
            (true, Locale::Uk) => "Ви потрапили в першу десятку!".into(),
            (false, Locale::En) => format!(
                "You reached the {rank}{} place on the top {entrymax} list.",
                crate::ending::ordin(rank)
            ),
            (false, Locale::Uk) => {
                format!("Ви посіли {rank}-е місце в списку з {entrymax} найкращих.")
            }
        }
    }

    /// C `topten`: "You didn't beat your previous score of %ld points.".
    pub fn topten_not_beaten(points: i64, locale: Locale) -> String {
        match locale {
            Locale::En => format!("You didn't beat your previous score of {points} points."),
            Locale::Uk => format!(
                "Ви не перевершили свій попередній результат у {}.",
                uk_n(points, "очко", "очки", "очок")
            ),
        }
    }

    /// C `topten.c outheader`: the left and right column titles.
    pub fn topten_header(locale: Locale) -> (&'static str, &'static str) {
        match locale {
            Locale::En => (" No  Points     Name", "Hp [max]"),
            Locale::Uk => (" №   Очки       Ім'я", "Зд [макс]"),
        }
    }

    /// C `topten.c outentry`: the fate words by key; `female` picks C's
    /// "her"/"demigoddess".
    pub fn topten_fate(key: &str, female: bool, locale: Locale) -> String {
        let en = match (key, female) {
            ("escaped", _) => "escaped the dungeon",
            ("ascended", true) => "ascended to demigoddess-hood",
            ("ascended", false) => "ascended to demigod-hood",
            ("quit", _) => "quit",
            ("starved", _) => "starved to death",
            ("choked", true) => "choked on her food",
            ("choked", false) => "choked on his food",
            ("poisoned", _) => "was poisoned",
            ("crushed", _) => "was crushed to death",
            ("petrified", _) => "turned to stone",
            _ => "died",
        };
        if locale == Locale::En {
            return en.into();
        }
        match key {
            "escaped" => "втік з підземелля",
            "ascended" => "вознісся",
            "quit" => "вийшов з гри",
            "starved" => "помер з голоду",
            "choked" => "вдавився їжею",
            "poisoned" => "отруївся",
            "crushed" => "був розчавлений",
            "petrified" => "скам'янів",
            _ => "помер",
        }
        .into()
    }

    /// C `outentry`: " in %s", " on level %d", " [max %d]", "[max level %d]".
    pub fn topten_where(
        dungeon: &str,
        level: Option<i32>,
        max: Option<i32>,
        locale: Locale,
    ) -> String {
        let (on, mx) = match locale {
            Locale::En => (" on level", " [max"),
            Locale::Uk => (" на рівні", " [макс"),
        };
        let mut s = match locale {
            Locale::En => format!(" in {dungeon}"),
            Locale::Uk => format!(" в {dungeon}"),
        };
        if let Some(l) = level {
            s.push_str(&format!("{on} {l}"));
        }
        if let Some(m) = max {
            s.push_str(&format!("{mx} {m}]"));
        }
        s
    }

    /// C `outentry`: " on the %s Plane" (Astral) or " on the Plane of %s",
    /// by C's plane name ("Astral", "Water", "Fire", "Air", "Earth", "Void").
    pub fn topten_plane(plane: &str, locale: Locale) -> String {
        let uk = match plane {
            "Astral" => "Астральному Плані",
            "Water" => "Плані Води",
            "Fire" => "Плані Вогню",
            "Air" => "Плані Повітря",
            "Earth" => "Плані Землі",
            _ => "Плані Порожнечі",
        };
        match (plane, locale) {
            ("Astral", Locale::En) => " on the Astral Plane".into(),
            (p, Locale::En) => format!(" on the Plane of {p}"),
            (_, Locale::Uk) => format!(" на {uk}"),
        }
    }

    /// C `outentry`: "[max level %d]" after an escape.
    pub fn topten_max_level(max: i32, locale: Locale) -> String {
        match locale {
            Locale::En => format!("[max level {max}]"),
            Locale::Uk => format!("[макс. рівень {max}]"),
        }
    }

    /// C `dump_everything`, `show_spells` and `genl_outrip(0, ...)`:
    /// headings by key.
    pub fn dump_heading(key: &str, locale: Locale) -> &'static str {
        match (key, locale) {
            ("inventory", Locale::En) => "Inventory:",
            ("inventory", Locale::Uk) => "Інвентар:",
            ("game_over", Locale::En) => "Game over:",
            ("game_over", Locale::Uk) => "Гру завершено:",
            ("no_vanquished", Locale::En) => "No creatures were vanquished.",
            ("no_vanquished", Locale::Uk) => "Жодної істоти не переможено.",
            // C: spell.c show_spells
            ("no_spells", Locale::En) => "You didn't know any spells.",
            ("no_spells", Locale::Uk) => "Ви не знали жодного закляття.",
            ("spells", Locale::En) => "Spells:",
            ("spells", Locale::Uk) => "Закляття:",
            (_, Locale::En) => "No species were genocided or became extinct.",
            (_, Locale::Uk) => "Жоден вид не винищено і жоден не вимер.",
        }
    }

    /// C `dump_everything`: the game's dates (yyyy-mm-dd).
    pub fn dump_dates(began: &str, ended: &str, locale: Locale) -> String {
        match locale {
            Locale::En => format!("Game began {began}, ended {ended}."),
            Locale::Uk => format!("Гру розпочато {began}, завершено {ended}."),
        }
    }
}
