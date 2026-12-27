//! Texts of the lists of what is in sight and of `#lookaround` (C pager.c `look_all`,
//! `look_traps`, `look_engrs`; cmd.c `lookaround_known_room`).

use nethacked_types::Locale;

use crate::{an, Messages};

/// What a list is of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InSight {
    Monsters,
    Objects,
    Traps,
    Engravings,
}

impl InSight {
    fn name(self, locale: Locale) -> &'static str {
        let (en, uk) = match self {
            Self::Monsters => ("monsters", "чудовиська"),
            Self::Objects => ("objects", "предмети"),
            Self::Traps => ("traps", "пастки"),
            Self::Engravings => ("engravings", "написи"),
        };
        match locale {
            Locale::En => en,
            Locale::Uk => uk,
        }
    }

    /// The Ukrainian name after "no".
    fn none(self) -> &'static str {
        match self {
            Self::Monsters => "чудовиськ",
            Self::Objects => "предметів",
            Self::Traps => "пасток",
            Self::Engravings => "написів",
        }
    }

    /// Traps and engravings are remembered under what covers them.
    fn remembered(self) -> bool {
        matches!(self, Self::Traps | Self::Engravings)
    }
}

/// How well the hero knows the size of a room.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoomKnown {
    /// She is in it and sees all of it.
    IsIn,
    Remembers,
    /// She has seen only its bounds.
    Guesses,
}

/// "square 3 by 3" (C `selection_size_description`) as Ukrainian needs it: the shape in the
/// ending of a feminine noun, and the size.
fn uk_shape(size: &str, ending: &str) -> (String, String) {
    let (shape, size) = match size.find(|c: char| c.is_ascii_digit()) {
        Some(at) => (size[..at].trim(), size[at..].replace("by", "на")),
        None => (size, String::new()),
    };
    let shape = match shape {
        "square" => format!("квадратн{ending} "),
        "rectangular" => format!("прямокутн{ending} "),
        _ => String::new(),
    };
    let irregular = if shape.is_empty() {
        " неправильної форми"
    } else {
        ""
    };
    (shape, format!("{irregular} {size}"))
}

impl Messages {
    /// The first line of a list; `near` is where the hero is, of a list that goes no further
    /// than she throws.
    pub fn list_in_sight(what: InSight, near: Option<&str>, locale: Locale) -> String {
        let name = what.name(locale);
        match (locale, what.remembered(), near) {
            (Locale::En, true, Some(_)) => format!("Nearby seen or remembered {name}:"),
            (Locale::En, true, None) => format!("Seen or remembered {name} on this level:"),
            (Locale::En, false, Some(at)) => {
                let name = crate::capitalize_first(name);
                format!("{name} currently shown near {at}:")
            }
            (Locale::En, false, None) => format!("All {name} currently shown on the map:"),
            (Locale::Uk, true, Some(_)) => format!("Бачені або пам'ятні {name} поблизу:"),
            (Locale::Uk, true, None) => format!("Бачені або пам'ятні {name} на цьому рівні:"),
            (Locale::Uk, false, Some(at)) => format!("Видимі {name} поблизу {at}:"),
            (Locale::Uk, false, None) => format!("Усі видимі на мапі {name}:"),
        }
    }

    /// The line in place of an empty list.
    pub fn none_in_sight(what: InSight, nearby: bool, locale: Locale) -> String {
        match (locale, what.remembered()) {
            (Locale::En, false) => {
                let at = if nearby { "nearby" } else { "on the map" };
                format!("No {} are currently shown {at}.", what.name(locale))
            }
            (Locale::En, true) => {
                let at = if nearby { " nearby" } else { "" };
                format!("No {} seen or remembered{at}.", what.name(locale))
            }
            (Locale::Uk, remembered) => {
                let at = match (nearby, remembered) {
                    (true, _) => " поблизу",
                    (false, false) => " на мапі",
                    (false, true) => "",
                };
                format!("Не видно жодних {}{at}.", what.none())
            }
        }
    }

    /// Where a hero is whose place is told by the way to it.
    pub fn near_her(spotted: bool, locale: Locale) -> &'static str {
        match (locale, spotted) {
            (Locale::En, true) => "you",
            (Locale::En, false) => "your position",
            (Locale::Uk, true) => "вас",
            (Locale::Uk, false) => "вашого місця",
        }
    }

    /// What lies over a trap or an engraving, by its symbol on the map.
    pub fn obscured_by(symbol: char, locale: Locale) -> String {
        match locale {
            Locale::En => format!(", obscured by {symbol}"),
            Locale::Uk => format!(", закрито символом {symbol}"),
        }
    }

    /// An engraving in the list: its name with its text, as a look says it, without the words
    /// that every row would repeat.
    // C: part of look_engrs (pager.c), strsubst
    pub fn engraving_in_list(name: &str, stone: bool) -> &str {
        let repeated: &[&str] = match stone {
            true => &["grave with ", "grave whose "],
            false => &["engraving with "],
        };
        let cut = repeated.iter().find_map(|r| name.strip_prefix(r));
        cut.unwrap_or(name)
    }

    /// The hero's room, or the one beside her; `size` is C's `selection_size_description`.
    pub fn known_room(
        known: RoomKnown,
        here: bool,
        size: &str,
        room: bool,
        locale: Locale,
    ) -> String {
        use RoomKnown as R;
        if locale == Locale::En {
            let what = if here { "this" } else { "that" };
            let size = an(size);
            let place = if room { "room" } else { "area" };
            return match known {
                R::IsIn => format!("You are in {size} {place}."),
                R::Remembers => format!("You remember {what} as {size} {place}."),
                R::Guesses => format!("You guess {what} to be {size} {place}."),
            };
        }
        let (ending, noun) = match known {
            R::IsIn => ("ій", ["ділянці", "кімнаті"]),
            R::Remembers => ("у", ["ділянку", "кімнату"]),
            R::Guesses => ("а", ["ділянка", "кімната"]),
        };
        let (shape, size) = uk_shape(size, ending);
        let place = format!("{shape}{}{size}", noun[usize::from(room)]);
        let what = if here { "це" } else { "те" };
        match known {
            R::IsIn => format!("Ви в {place}."),
            R::Remembers => format!("Ви пам'ятаєте {what} як {place}."),
            R::Guesses => format!("Ви гадаєте, що {what} {place}."),
        }
    }

    /// The hero's room, or the one beside her, of which she has not seen enough.
    pub fn unknown_room(here: bool, locale: Locale) -> &'static str {
        match (locale, here) {
            (Locale::En, true) => "You can't guess the size of this area.",
            (Locale::En, false) => "You can't guess the size of that area.",
            (Locale::Uk, true) => "Ви не можете вгадати розмір цієї ділянки.",
            (Locale::Uk, false) => "Ви не можете вгадати розмір тієї ділянки.",
        }
    }

    /// A word of the way to a square (C `dxdy_to_dist_descr`): "here", a direction, or the
    /// letter of one.
    pub fn way_word(en: &'static str, locale: Locale) -> &'static str {
        match (locale, en) {
            (Locale::En, _) => en,
            (Locale::Uk, "n") => "пн",
            (Locale::Uk, "s") => "пд",
            (Locale::Uk, "w") => "зх",
            (Locale::Uk, "e") => "сх",
            (Locale::Uk, _) => crate::enlightenment_word(en, locale),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_room_has_its_size_in_both_languages() {
        let room = |known, size, loc| Messages::known_room(known, true, size, true, loc);
        assert_eq!(
            room(RoomKnown::Guesses, "irregularly shaped 7 by 5", Locale::En),
            "You guess this to be an irregularly shaped 7 by 5 room."
        );
        assert_eq!(
            room(RoomKnown::IsIn, "square 3 by 3", Locale::Uk),
            "Ви в квадратній кімнаті 3 на 3."
        );
        assert_eq!(
            room(
                RoomKnown::Remembers,
                "irregularly shaped 7 by 5",
                Locale::Uk
            ),
            "Ви пам'ятаєте це як кімнату неправильної форми 7 на 5."
        );
    }
}
