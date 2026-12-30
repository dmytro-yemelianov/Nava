//! Words of the hero's pages that agree with someone, or take a case.

use nethacked_types::Locale;

use crate::imagined::{Case, UkGender};
use crate::{enlightenment_word, t_item, Messages};

/// The gods of C's role table that it marks with "_" (role.c `roles[]`).
const GODDESSES: [&str; 6] = [
    "Ishtar",
    "Athena",
    "Brigit",
    "Venus",
    "Amaterasu Omikami",
    "The Lady",
];

impl Messages {
    /// Is C's god `god` a goddess.
    pub fn is_goddess(god: &str) -> bool {
        GODDESSES.contains(&god)
    }

    /// The race, C's noun, as a man or a woman of it is called.
    pub fn race_of(noun: &str, female: bool) -> String {
        let of_women = match noun {
            "human" => Some("людина"),
            "elf" => Some("ельфійка"),
            "dwarf" => Some("дворфиня"),
            "gnome" => Some("гномка"),
            "orc" => Some("орчиця"),
            _ => None,
        };
        match of_women.filter(|_| female) {
            Some(word) => word.into(),
            None => crate::t_monster(noun, Locale::Uk),
        }
    }

    /// A Ukrainian adjective, given in the masculine, of a woman.
    pub fn of_a_woman(word: &str) -> String {
        crate::imagined::adjective(word, UkGender::Feminine, Case::Nominative)
    }

    /// C `weapon_descr` of what she holds, as the object of the sentence.
    pub fn wielded_uk(descr: &str) -> String {
        // the skills' names that are no item's
        let skill = match descr {
            "saber" => Some("шабля"),
            "hammer" => Some("молот"),
            "polearm" => Some("древкова зброя"),
            "whip" => Some("батіг"),
            "wand" => Some("паличка"),
            "iron ball" => Some("залізна куля"),
            "iron chain" => Some("залізний ланцюг"),
            _ => None,
        };
        if let Some(word) = skill {
            return crate::acc(word);
        }
        let word = enlightenment_word(descr, Locale::Uk);
        match word == descr {
            true => crate::acc(t_item(descr, Locale::Uk)),
            false => crate::acc(word),
        }
    }

    /// C `setopt_cmd`, which the help's lines name.
    pub fn setopt_cmd(locale: Locale) -> &'static str {
        match locale {
            Locale::En => "'#optionsfull' or 'm O'",
            Locale::Uk => "'#optionsfull' чи 'm O'",
        }
    }
}
