//! Texts of the end-of-game pages:
//! the dungeon overview (`dungeon.c show_overview`), the
//! score list (`topten.c`) and the dumplog (`end.c dump_everything`).
//! Owned by the agent lane.

use crate::counts::uk_n;
use crate::{Locale, Messages};

impl Messages {
    /// Where the hero's game ended, as "in" or "в" takes it.
    pub fn dungeon_at(dnum: i32, locale: Locale) -> &'static str {
        match locale {
            Locale::En => Self::dungeon_name(dnum, locale),
            Locale::Uk => Self::dungeon_name_in(dnum),
        }
    }

    /// "в Геєнні", "у Форті Лудіос": the preposition before a place.
    pub(crate) fn into_place_uk(place: &str) -> &'static str {
        match place.starts_with(['В', 'Ф']) {
            true => "у",
            false => "в",
        }
    }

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

    /// C `topten`: a game of the debug or the explore mode leaves the record alone.
    pub fn topten_not_checked(wizard: bool, locale: Locale) -> &'static str {
        match (wizard, locale) {
            (true, Locale::En) => {
                "Since you were in wizard mode, the score list will not be checked."
            }
            (false, Locale::En) => {
                "Since you were in discover mode, the score list will not be checked."
            }
            (true, Locale::Uk) => {
                "Ви грали в режимі чаклуна, тому список результатів не перевірятиметься."
            }
            (false, Locale::Uk) => {
                "Ви грали в режимі відкриттів, тому список результатів не перевірятиметься."
            }
        }
    }

    /// C `prscore`: no entry is wanted. `names` are the players asked for, `count` of them.
    pub fn no_scores_for(names: &str, count: usize, current_ver: bool, locale: Locale) -> String {
        match locale {
            Locale::En => {
                let current = if current_ver { "current " } else { "" };
                let whom = match count {
                    0 => "you".into(),
                    1 => names.to_string(),
                    _ => format!("any of {names}"),
                };
                format!("Cannot find any {current}entries for {whom}.")
            }
            Locale::Uk => {
                let current = if current_ver {
                    " поточної версії"
                } else {
                    ""
                };
                let whom = match count {
                    0 => "вас".into(),
                    1 => names.to_string(),
                    _ => format!("жодного з {names}"),
                };
                format!("Не знайдено записів{current} для {whom}.")
            }
        }
    }

    /// C `prscore`: how `program` is asked for scores.
    pub fn scores_usage(program: &str, locale: Locale) -> [String; 2] {
        match locale {
            Locale::En => [
                format!("Usage: {program} -s [-v] <playertypes> [maxrank] [playernames]"),
                "Player types are: [-p role] [-r race]".into(),
            ],
            Locale::Uk => [
                format!("Використання: {program} -s [-v] <типи гравців> [макс. місце] [імена]"),
                "Типи гравців: [-p роль] [-r раса]".into(),
            ],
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
    /// "her"/"demigoddess", and the Ukrainian verb.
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
        if female {
            return match key {
                "escaped" => "втекла з підземелля",
                "ascended" => "вознеслася",
                "quit" => "вийшла з гри",
                "starved" => "померла з голоду",
                "choked" => "вдавилася їжею",
                "poisoned" => "отруїлася",
                "crushed" => "була розчавлена",
                "petrified" => "скам'яніла",
                _ => "померла",
            }
            .into();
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
            Locale::Uk => format!(" {} {dungeon}", Self::into_place_uk(dungeon)),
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
