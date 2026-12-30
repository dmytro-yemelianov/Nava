//! A finished Ukrainian name, given in the nominative, put in the case a line
//! needs: the head noun from the tables of forms, the words before it by
//! rule, what follows it as it is. A phrase with no known head, or with a
//! word before it that does not agree with it, stays whole.

mod lexicon;

use crate::imagined::{adjective, Case, UkGender};
use lexicon::{entries, Entry};

/// The pronouns that stand where a name does: nom,gen,dat,acc,ins,loc.
const PRONOUNS: &[[&str; 6]] = &[
    ["ви", "вас", "вам", "вас", "вами", "вас"],
    ["щось", "чогось", "чомусь", "щось", "чимось", "чомусь"],
    ["хтось", "когось", "комусь", "когось", "кимось", "комусь"],
];

/// C's "poor" before a name, a noun beside the noun.
const POOR: [&str; 6] = [
    "бідолаха",
    "бідолахи",
    "бідоласі",
    "бідолаху",
    "бідолахою",
    "бідоласі",
];

/// `phrase` in `case`, or as it is when it cannot be declined whole.
pub fn decline(phrase: &str, case: Case) -> String {
    if case == Case::Nominative {
        return phrase.into();
    }
    if let Some(forms) = pronoun(phrase) {
        return like(phrase, forms[case as usize]);
    }
    parse(phrase)
        .and_then(|p| p.say(case, false))
        .unwrap_or_else(|| phrase.into())
}

/// An adjective, given in the masculine, as it agrees with `name`; a name of no
/// known gender takes the neuter. Other words of a state stay as they are.
pub(crate) fn agreeing(state: &str, name: &str, many: bool) -> String {
    let gender = match gender_of(name) {
        _ if many => UkGender::Plural,
        Some(gender) => gender,
        None => UkGender::Neuter,
    };
    let (first, rest) = match state.find(' ') {
        Some(at) => state.split_at(at),
        None => (state, ""),
    };
    let first = crate::imagined::adjective(first, gender, Case::Nominative);
    format!("{first}{rest}")
}

/// The hero's own `phrase` in `case`: "вашої кулі".
pub fn yours(phrase: &str, case: Case) -> String {
    let possessive = match gender_of(phrase) {
        Some(UkGender::Feminine) => "ваша",
        Some(UkGender::Neuter) => "ваше",
        Some(UkGender::Plural) => "ваші",
        _ => "ваш",
    };
    decline(&format!("{possessive} {phrase}"), case)
}

/// The accusative, for a line's object.
pub(crate) fn acc(name: impl AsRef<str>) -> String {
    decline(name.as_ref(), Case::Accusative)
}

/// The genitive.
pub(crate) fn gnt(name: impl AsRef<str>) -> String {
    decline(name.as_ref(), Case::Genitive)
}

/// The dative.
pub(crate) fn dat(name: impl AsRef<str>) -> String {
    decline(name.as_ref(), Case::Dative)
}

/// The instrumental.
pub(crate) fn ins(name: impl AsRef<str>) -> String {
    decline(name.as_ref(), Case::Instrumental)
}

/// The locative.
pub(crate) fn loc_(name: impl AsRef<str>) -> String {
    decline(name.as_ref(), Case::Locative)
}

pub(crate) fn yours_gnt(name: impl AsRef<str>) -> String {
    yours(name.as_ref(), Case::Genitive)
}

pub(crate) fn yours_ins(name: impl AsRef<str>) -> String {
    yours(name.as_ref(), Case::Instrumental)
}

/// The form of `phrase` that stands after the number `n` as a subject or a
/// direct object: "шакал", "шакали", "сіткових жуків".
pub fn counted_form(n: u64, phrase: &str) -> String {
    let Some(parsed) = parse(phrase) else {
        return phrase.into();
    };
    let said = match (n % 10, n % 100) {
        (_, 11..=14) => parsed.say(Case::Genitive, true),
        (1, _) => None,
        (2..=4, _) => parsed.say(Case::Nominative, true),
        _ => parsed.say(Case::Genitive, true),
    };
    said.unwrap_or_else(|| phrase.into())
}

/// The number with its name: "3 шакали".
pub fn counted(n: u64, phrase: &str) -> String {
    format!("{n} {}", counted_form(n, phrase))
}

/// What a name's head noun makes the words about it agree with.
pub fn gender_of(phrase: &str) -> Option<UkGender> {
    parse(phrase).map(|p| p.entry.gender)
}

/// Whether the head of `phrase` has its forms.
pub fn known(phrase: &str) -> bool {
    pronoun(phrase).is_some() || parse(phrase).is_some()
}

fn pronoun(phrase: &str) -> Option<&'static [&'static str; 6]> {
    let lower = phrase.to_lowercase();
    PRONOUNS.iter().find(|p| p[0] == lower)
}

struct Parsed<'a> {
    words: Vec<&'a str>,
    /// The head is `words[at..end]`; `tail` is its punctuation.
    at: usize,
    end: usize,
    tail: &'a str,
    entry: &'static Entry,
}

/// The longest known head, at the first word it can begin at.
fn parse(phrase: &str) -> Option<Parsed<'_>> {
    let words: Vec<&str> = phrase.split(' ').collect();
    for at in 0..words.len() {
        for end in (at + 1..=words.len().min(at + 4)).rev() {
            let joined = words[at..end].join(" ");
            let head = joined.trim_end_matches([',', '.', '!', '?', ':', ';', '…']);
            let Some(entry) = entries().get(&head.to_lowercase()) else {
                continue;
            };
            let tail = &words[end - 1][words[end - 1].len() - (joined.len() - head.len())..];
            let agrees = |w: &&str| modifier(w, entry.gender, Case::Nominative, false).is_some();
            if words[..at].iter().all(agrees) {
                return Some(Parsed {
                    words,
                    at,
                    end,
                    tail,
                    entry,
                });
            }
        }
    }
    None
}

impl Parsed<'_> {
    fn say(&self, case: Case, plural: bool) -> Option<String> {
        let entry = self.entry;
        let plural = plural || entry.gender == UkGender::Plural;
        let gender = match plural {
            true => UkGender::Plural,
            false => entry.gender,
        };
        let head = entry.form(case, plural)?;
        let living = entry.animate && matches!(gender, UkGender::Masculine | UkGender::Plural);
        let said = case;
        let case = match case {
            Case::Accusative if living => Case::Genitive,
            other => other,
        };
        let mut out: Vec<String> = Vec::new();
        for word in &self.words[..self.at] {
            let case = if word.to_lowercase() == POOR[0] {
                said
            } else {
                case
            };
            out.push(modifier(word, entry.gender, case, plural)?);
        }
        out.push(like(self.words[self.at], head) + self.tail);
        out.extend(self.words[self.end..].iter().map(|w| w.to_string()));
        Some(out.join(" "))
    }
}

/// `form` with the capital letter `model` begins with.
fn like(model: &str, form: &str) -> String {
    match model.chars().next().is_some_and(char::is_uppercase) {
        true => crate::capitalize_first(form),
        false => form.into(),
    }
}

/// A word before a head of `gender`, as it is said in `case` (and in the
/// plural); `None` when it is no word that can stand there.
fn modifier(word: &str, gender: UkGender, case: Case, plural: bool) -> Option<String> {
    let lower = word.to_lowercase();
    if lower == "дуже" || lower == "геть" || !lower.chars().any(char::is_alphabetic) {
        // a bare count takes its noun with it into another number
        let count = !lower.is_empty() && lower.chars().all(|c| c.is_ascii_digit());
        return (!count).then(|| word.into());
    }
    if lower == "бідолаха" {
        return (!plural).then(|| like(word, POOR[case as usize]));
    }
    let stem = adjective_stem(&lower, gender)?;
    let gender = match plural {
        true => UkGender::Plural,
        false => gender,
    };
    let unchanged = case == Case::Nominative && !plural;
    Some(match unchanged {
        true => word.into(),
        false => like(word, &adjective(&stem, gender, case)),
    })
}

/// The stems of the soft adjectives: their other genders end like hard ones
/// but for the softness.
const SOFT: [&str; 9] = [
    "син",
    "порожн",
    "верхн",
    "нижн",
    "середн",
    "передн",
    "задн",
    "справжн",
    "освітн",
];

/// The masculine nominative of an adjective that agrees with `gender`.
fn adjective_stem(word: &str, gender: UkGender) -> Option<String> {
    if let Some(possessive) = ["ваш", "наш"].iter().find(|p| word.starts_with(**p)) {
        let ending = &word[possessive.len()..];
        let fits = match gender {
            UkGender::Masculine => "",
            UkGender::Feminine => "а",
            UkGender::Neuter => "е",
            UkGender::Plural => "і",
        };
        return (ending == fits).then(|| (*possessive).into());
    }
    let endings: &[&str] = match gender {
        UkGender::Masculine => &["ий", "ій"],
        UkGender::Feminine => &["а", "я"],
        UkGender::Neuter => &["е", "є"],
        UkGender::Plural => &["і"],
    };
    let stem = endings.iter().find_map(|e| word.strip_suffix(e))?;
    let soft = SOFT.iter().any(|s| stem.ends_with(s));
    Some(format!("{stem}{}", if soft { "ій" } else { "ий" }))
}
