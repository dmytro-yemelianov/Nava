//! The other way round: a Ukrainian name a player types, as the English text
//! that C's own parsers read. The words are those of the tables the game shows
//! names with, in every form `declension` gives them; nothing else is listed
//! here but the words `doname` puts around a name.

use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use nethacked_data::symbols::MONSTER_CLASS_SYMS;
use nethacked_data::{MonsterSpeciesId, PMNAMES};

use crate::declension::{counted_form, decline};
use crate::imagined::Case;
use crate::{t_explain, t_monster, Locale};

pub use wish::Lexicon;

mod wish;

/// Whether the text has a letter only a Ukrainian name has; anything else is
/// C's parser's, as it was typed.
pub fn is_ukrainian(text: &str) -> bool {
    text.chars().any(|c| ('\u{400}'..='\u{4ff}').contains(&c))
}

/// Lower case, one apostrophe, a hyphen as a space, one space between words.
fn normalize(text: &str) -> String {
    let lower: String = text
        .to_lowercase()
        .chars()
        .map(|c| match c {
            '’' | 'ʼ' | '‘' | '`' | '′' => '\'',
            '-' => ' ',
            c => c,
        })
        .collect();
    let words = lower.split_whitespace().map(|w| match w {
        // the game shows "чарування", a player may well write the longer word
        "зачарування" => "чарування",
        w => w,
    });
    words.collect::<Vec<_>>().join(" ")
}

/// The forms of a name: the singular cases, and the plural ones that are not
/// also singular.
fn forms(name: &str) -> (Vec<String>, Vec<String>) {
    use Case::{Accusative, Dative, Genitive, Instrumental, Locative, Nominative};
    let cases = [
        Nominative,
        Genitive,
        Dative,
        Accusative,
        Instrumental,
        Locative,
    ];
    let one: Vec<String> = cases
        .iter()
        .map(|&case| normalize(&decline(name, case)))
        .collect();
    let seen: HashSet<&String> = one.iter().collect();
    let many = [2, 5].map(|n| normalize(&counted_form(n, name)));
    let many = many.into_iter().filter(|f| !seen.contains(f)).collect();
    (one, many)
}

/// Ukrainian forms of names, each with the English name it means.
#[derive(Debug, Default)]
struct Names(HashMap<String, (String, bool)>);

impl Names {
    /// From `(english, ukrainian)` pairs. A name's own nominative wins over a
    /// form of another one, and the first of two over the second.
    fn new(pairs: &[(String, String)]) -> Self {
        let pairs: Vec<_> = pairs.iter().filter(|(_, uk)| is_ukrainian(uk)).collect();
        let mut names = Self::default();
        for (en, uk) in &pairs {
            names.add(normalize(uk), en, false);
        }
        for (en, uk) in &pairs {
            let (one, many) = forms(uk);
            one.into_iter().for_each(|f| names.add(f, en, false));
            many.into_iter().for_each(|f| names.add(f, en, true));
        }
        names
    }

    fn add(&mut self, form: String, en: &str, many: bool) {
        self.0.entry(form).or_insert_with(|| (en.into(), many));
    }

    /// The English name of a normalized form, and whether it is a plural.
    fn get(&self, form: &str) -> Option<(&str, bool)> {
        self.0.get(form).map(|(en, many)| (en.as_str(), *many))
    }
}

/// Every name of C's `pmnames[]` that has a Ukrainian one.
fn monsters() -> &'static Names {
    static MONSTERS: LazyLock<Names> = LazyLock::new(|| {
        let mut pairs = Vec::new();
        // the neuter name first, then the male and the female
        for gender in [2, 0, 1] {
            for species in MonsterSpeciesId::all() {
                if let Some(en) = PMNAMES[species.index()][gender] {
                    pairs.push((en.to_string(), t_monster(en, Locale::Uk)));
                }
            }
        }
        // `pmnames[]` calls both forms of a were "wererat"; C reads the other
        // name too (`name_to_mon`'s alternate spellings)
        for en in ["human wererat", "human werejackal", "human werewolf"] {
            pairs.push((en.to_string(), t_monster(en, Locale::Uk)));
        }
        Names::new(&pairs)
    });
    &MONSTERS
}

/// The English name of the monster `typed` names in Ukrainian.
pub fn monster(typed: &str) -> Option<&'static str> {
    let (en, _) = monsters().get(&normalize(typed))?;
    Some(as_written(en, typed))
}

/// "Медуза" is Medusa and "медуза" the jellyfish: only the capital letter tells
/// them apart.
fn as_written<'a>(en: &'a str, typed: &str) -> &'a str {
    match en {
        "Medusa" | "jellyfish" if typed.contains("медуз") => "jellyfish",
        "Medusa" | "jellyfish" => "Medusa",
        en => en,
    }
}

/// The English description of the monster class `typed` names in Ukrainian: its
/// whole Ukrainian description, one side of its "або", or one word of it, as C
/// `name_to_monclass` takes a word of the English one.
pub fn monster_class(typed: &str) -> Option<&'static str> {
    let asked = normalize(typed);
    if !is_ukrainian(&asked) {
        return None;
    }
    // C's `truematch[]`: a demon is '&', not an imp
    if ["демон", "демони", "демонів", "диявол", "дияволи"].contains(&asked.as_str())
    {
        return class_by(|_, symbol| symbol == '&');
    }
    let is = |name: &str| {
        let (one, many) = forms(name);
        one.contains(&asked) || many.contains(&asked) || normalize(name) == asked
    };
    let whole = class_by(|uk, _| is(uk) || uk.split(" або ").any(is));
    whole.or_else(|| {
        const NOT_ALONE: [&str; 5] = ["або", "інший", "інша", "інше", "та"];
        let word = |w: &str| !NOT_ALONE.contains(&w) && is(w);
        class_by(|uk, _| uk.split(' ').any(word))
    })
}

fn class_by(test: impl Fn(&str, char) -> bool) -> Option<&'static str> {
    let found = MONSTER_CLASS_SYMS
        .iter()
        .find(|class| test(&t_explain(class.explain, Locale::Uk), class.symbol));
    found.map(|class| class.explain)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn monsters_read_in_any_form_case_and_spelling() {
        for typed in [
            "мураха-солдат",
            "Мураха Солдат",
            "мурахи-солдата",
            "МУРАХУ-СОЛДАТА",
        ] {
            assert_eq!(monster(typed), Some("soldier ant"), "{typed}");
        }
        assert_eq!(monster("лишайник"), Some("lichen"));
        assert_eq!(monster("Медузу"), Some("Medusa"));
        assert_eq!(monster("медузу"), Some("jellyfish"));
        for (en, uk) in [
            ("wererat", "пацюк"),
            ("werejackal", "шакал"),
            ("werewolf", "вовк"),
        ] {
            let human = format!("human {en}");
            assert_eq!(
                monster(&format!("перевертень-{uk} (людина)")),
                Some(human.as_str())
            );
        }
        assert_eq!(monster("soldier ant"), None);
        assert_eq!(monster("абракадабра"), None);
    }

    #[test]
    fn classes_read_by_their_ukrainian_descriptions() {
        assert_eq!(monster_class("мураха"), Some("ant or other insect"));
        assert_eq!(monster_class("дракони"), Some("dragon"));
        assert_eq!(monster_class("ліч"), Some("lich"));
        assert_eq!(monster_class("демон"), Some("major demon"));
        assert_eq!(monster_class("або"), None);
        assert_eq!(monster_class("dragon"), None);
    }
}
