//! A Ukrainian line written with the human word for a part of her body, told
//! with the word C's `body_part` gave: the same case and number from U1's
//! table, and what agrees with it.

use super::{adjective, Case, UkGender};
use crate::body_parts::{body_part_names, body_part_uk, BodyPart};
use crate::grammar::makeplural;
use crate::Locale;

const CASES: [Case; 6] = [
    Case::Nominative,
    Case::Accusative,
    Case::Genitive,
    Case::Dative,
    Case::Instrumental,
    Case::Locative,
];

/// "ваш" in `CASES`' order: masculine, feminine, neuter.
#[rustfmt::skip]
const YOUR: [[&str; 6]; 3] = [
    ["ваш", "ваш", "вашого", "вашому", "вашим", "вашому"],
    ["ваша", "вашу", "вашої", "вашій", "вашою", "вашій"],
    ["ваше", "ваше", "вашого", "вашому", "вашим", "вашому"],
];

/// The adjectives that stand before a part's name in these lines.
const ADJECTIVES: [&str; 4] = ["правий", "лівий", "вільний", "голий"];

/// The part C's `body_part` or its `makeplural` named, and whether several.
fn named(en: &str) -> Option<(BodyPart, bool)> {
    if let Some(part) = body_part_uk(en) {
        return Some((part, false));
    }
    // the callers pluralize as C does: "rear hooves", "setae", "hyphae"
    let one = body_part_names().find(|one| makeplural(one) == en)?;
    Some((body_part_uk(one)?, true))
}

/// The word for `en` in `case`, several of them when `en` is plural.
pub(crate) fn body_word(en: &str, case: Case) -> Option<&'static str> {
    named(en).map(|(part, many)| match many {
        true => part.plural(case),
        false => part.singular(case),
    })
}

/// "your" and the name of the part C calls `en`, as the object or subject of
/// no verb: "ваш кінчик пазура".
pub(crate) fn your_part_uk(en: &str) -> Option<String> {
    let (part, many) = named(en)?;
    let several = many || part.gender == UkGender::Plural;
    let (your, word) = match several {
        true => ("ваші", part.plural(Case::Nominative)),
        false => (YOUR[row(part.gender)][0], part.singular(Case::Nominative)),
    };
    Some(format!("{your} {word}"))
}

/// The question of the ring's finger: "which", "right" and "left" agree with
/// what her form wears it on.
pub(crate) fn ring_question_uk(finger: &str) -> String {
    let (part, many) = match named(finger).or_else(|| named("finger")) {
        Some(found) => found,
        None => return "На який палець надіти каблучку?".into(),
    };
    let gender = match many {
        true => UkGender::Plural,
        false => part.gender,
    };
    let word = match many {
        true => part.plural(Case::Accusative),
        false => part.singular(Case::Accusative),
    };
    let word = match gender {
        UkGender::Plural => part.plural(Case::Nominative),
        _ => word,
    };
    let (which, right, left) = match gender {
        UkGender::Masculine => ("який", "правий", "лівий"),
        UkGender::Feminine => ("яку", "права", "ліва"),
        UkGender::Neuter => ("яке", "праве", "ліве"),
        UkGender::Plural => ("які", "праві", "ліві"),
    };
    format!("На {which} {word} надіти каблучку, {right} (r) чи {left} (l)?")
}

/// The adjective `word` as it agrees with the part C calls `en`.
pub(crate) fn agreeing_uk(word: &str, en: &str) -> String {
    match named(en) {
        Some((_, true)) => adjective(word, UkGender::Plural, Case::Nominative),
        Some((part, false)) => adjective(word, part.gender, Case::Nominative),
        None => word.into(),
    }
}

/// A shopkeeper refuses with a shake of the head.
pub(crate) fn refusal_uk(shk: &str, head: &str) -> String {
    let part = body_word(head, Case::Instrumental).unwrap_or("головою");
    format!("{shk} хитає {part} на знак відмови.")
}

/// `line` with the Ukrainian words for `human` turned into those for `actual`.
pub(crate) fn body_line(line: String, locale: Locale, human: &str, actual: &str) -> String {
    let (Locale::Uk, false) = (locale, human == actual) else {
        return line;
    };
    let (Some((from, many)), Some((to, _))) = (named(human), named(actual)) else {
        return line;
    };
    // the lines of the feet say "нога", which is the word of the leg
    let leg = matches!(human, "foot" | "feet").then(|| body_part_uk("leg"));
    let leg = leg.flatten();
    let mut words: Vec<String> = line.split(' ').map(String::from).collect();
    for i in 0..words.len() {
        let (head, core, tail) = parts_of(&words[i]);
        let said = found(from, many, &core).or_else(|| found(leg?, many, &core));
        let Some((case, plural)) = said else {
            continue;
        };
        let case = placed(&words[..i], case, plural);
        let new = match plural {
            true => to.plural(case),
            false => to.singular(case),
        };
        words[i] = format!("{head}{}{tail}", like(&core, new));
        if !plural && from.gender != to.gender {
            for before in words[..i].iter_mut().rev().take(2) {
                *before = agreed(before, from.gender, to.gender, case);
            }
        }
    }
    words.join(" ")
}

/// Which case and number of `part` the word is; the number asked for first.
fn found(part: BodyPart, many: bool, word: &str) -> Option<(Case, bool)> {
    let word = word.to_lowercase();
    [many, !many].into_iter().find_map(|plural| {
        let form = |case| match plural {
            true => part.plural(case),
            false => part.singular(case),
        };
        let case = CASES.into_iter().find(|&case| form(case) == word)?;
        Some((case, plural))
    })
}

/// `case`, or the locative where the dative of the human word stands after a
/// preposition of place: "в голові", "в передньому сегменті".
fn placed(before: &[String], case: Case, plural: bool) -> Case {
    let near = before.iter().rev().take(2);
    let place = near
        .map(|w| w.to_lowercase())
        .any(|w| matches!(w.as_str(), "в" | "у" | "на"));
    match case {
        Case::Dative if place && !plural => Case::Locative,
        _ => case,
    }
}

/// A word, its punctuation apart.
fn parts_of(word: &str) -> (String, String, String) {
    let start = word.find(char::is_alphabetic).unwrap_or(word.len());
    let end = word[start..]
        .find(|c: char| !c.is_alphabetic() && c != '\'' && c != 'ʼ')
        .map_or(word.len(), |n| start + n);
    let part = |range: &str| range.to_string();
    (
        part(&word[..start]),
        part(&word[start..end]),
        part(&word[end..]),
    )
}

/// `new` with the first letter as large as `old`'s.
fn like(old: &str, new: &str) -> String {
    match old.starts_with(char::is_uppercase) {
        true => crate::capitalize_first(new),
        false => new.to_string(),
    }
}

/// The row of [`YOUR`] that agrees with `gender`.
fn row(gender: UkGender) -> usize {
    match gender {
        UkGender::Feminine => 1,
        UkGender::Neuter => 2,
        _ => 0,
    }
}

/// A possessive or an adjective of the old word's gender, given the new one's.
fn agreed(word: &str, from: UkGender, to: UkGender, case: Case) -> String {
    let (head, core, tail) = parts_of(word);
    let lower = core.to_lowercase();
    let at = CASES.iter().position(|&c| c == case).unwrap_or(0);
    let new = match YOUR[row(from)][at] == lower {
        true => Some(YOUR[row(to)][at].to_string()),
        false => ADJECTIVES
            .iter()
            .find(|base| adjective(base, from, case) == lower)
            .map(|base| adjective(base, to, case)),
    };
    new.map_or_else(
        || word.to_string(),
        |new| format!("{head}{}{tail}", like(&core, &new)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_takes_the_part_of_her_form() {
        let line = |s: &str, human, actual| body_line(s.into(), Locale::Uk, human, actual);
        let paw = body_part_uk("paw").unwrap();
        assert_eq!(
            line("Ваші руки сверблять.", "hands", "paws"),
            format!("Ваші {} сверблять.", paw.plural(Case::Nominative))
        );
        assert_eq!(
            line("Ваша рука поколює.", "hand", "hand"),
            "Ваша рука поколює."
        );
        let tentacle = body_part_uk("tentacle").unwrap();
        assert_eq!(
            line("Ваша права рука свербить!", "hand", "tentacle"),
            format!(
                "Ваше праве {} свербить!",
                tentacle.singular(Case::Nominative)
            )
        );
    }
}
