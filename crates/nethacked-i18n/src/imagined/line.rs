//! The imagined word in a Ukrainian line: the line is written with the true
//! word, whose ending tells the gender and case the imagined one takes.

use std::borrow::Cow;

use super::{hcolor_uk, hliquid_uk, Case, UkGender};
use crate::capitalize_first;

type Form = (&'static str, UkGender, Case);

/// The endings of a hard adjective, the longer before the shorter.
#[rustfmt::skip]
const HARD: &[Form] = &[
    ("ими", UkGender::Plural, Case::Instrumental),
    ("ого", UkGender::Masculine, Case::Genitive),
    ("ому", UkGender::Masculine, Case::Locative),
    ("ою", UkGender::Feminine, Case::Instrumental),
    ("ої", UkGender::Feminine, Case::Genitive),
    ("их", UkGender::Plural, Case::Genitive),
    ("ий", UkGender::Masculine, Case::Nominative),
    ("им", UkGender::Masculine, Case::Instrumental),
    ("ій", UkGender::Feminine, Case::Locative),
    ("а", UkGender::Feminine, Case::Nominative),
    ("у", UkGender::Feminine, Case::Accusative),
    ("е", UkGender::Neuter, Case::Nominative),
    ("є", UkGender::Neuter, Case::Nominative),
    ("і", UkGender::Plural, Case::Nominative),
];

/// The endings of a soft adjective ("синій").
#[rustfmt::skip]
const SOFT: &[Form] = &[
    ("ього", UkGender::Masculine, Case::Genitive),
    ("ьому", UkGender::Masculine, Case::Locative),
    ("ьою", UkGender::Feminine, Case::Instrumental),
    ("ьої", UkGender::Feminine, Case::Genitive),
    ("іми", UkGender::Plural, Case::Instrumental),
    ("іх", UkGender::Plural, Case::Genitive),
    ("ій", UkGender::Masculine, Case::Nominative),
    ("ім", UkGender::Masculine, Case::Instrumental),
    ("я", UkGender::Feminine, Case::Nominative),
    ("ю", UkGender::Feminine, Case::Accusative),
    ("є", UkGender::Neuter, Case::Nominative),
    ("і", UkGender::Plural, Case::Nominative),
];

/// The endings of "вода", "лава", "кислота".
const NOUN: &[(&str, Case)] = &[
    ("ою", Case::Instrumental),
    ("а", Case::Nominative),
    ("и", Case::Genitive),
    ("і", Case::Locative),
    ("у", Case::Accusative),
];

/// The true colors that a line names, by C's word, with the Ukrainian stem.
const COLOR_STEMS: &[(&str, &str)] = &[
    ("amber", "бурштинов"),
    ("black", "чорн"),
    ("blue", "син"),
    ("brown", "коричнев"),
    ("dark red", "темно-червон"),
    ("golden", "золотист"),
    ("golden", "золот"),
    ("golden", "золотав"),
    ("gray", "сір"),
    ("green", "зелен"),
    ("light blue", "блакитн"),
    ("orange", "помаранчев"),
    ("purple", "пурпуров"),
    ("red", "червон"),
    ("silver", "сріблясто"),
    ("silver", "срібляст"),
    ("ultraviolet", "ультрафіолетов"),
    ("white", "біл"),
];

const LIQUID_STEMS: &[(&str, &str)] = &[("acid", "кислот"), ("lava", "лав"), ("water", "вод")];

/// The words of `line` with their places; a hyphen and an apostrophe are part
/// of a word.
fn words(line: &str) -> impl Iterator<Item = (usize, &str)> {
    let part = |c: char| c.is_alphabetic() || matches!(c, '-' | '\'' | '’' | 'ʼ');
    line.split(move |c| !part(c))
        .filter(|w| !w.is_empty())
        .map(move |w| (w.as_ptr() as usize - line.as_ptr() as usize, w))
}

/// `line` with `seen` in place of `word`, which starts at `at`; a capital stays.
fn put(line: &str, at: usize, word: &str, seen: &str) -> String {
    let seen = match word.starts_with(char::is_uppercase) {
        true => capitalize_first(seen),
        false => seen.to_string(),
    };
    format!("{}{seen}{}", &line[..at], &line[at + word.len()..])
}

fn liquid(seen: &str, case: Case) -> Option<String> {
    hliquid_uk(seen).map(|noun| noun.form(case).to_string())
}

/// The liquid `seen` for `word`, a form of a true liquid.
pub(super) fn liquid_word(word: &str, seen: &str) -> Option<String> {
    let &(_, case) = NOUN.iter().find(|(end, _)| word.ends_with(end))?;
    liquid(seen, case)
}

/// The color `seen` for the adjective that starts `phrase` ("червоний колір").
pub(super) fn color_word(phrase: &str, seen: &str) -> Option<String> {
    let (at, word) = words(phrase).next()?;
    let soft = word.ends_with("ій") || word.ends_with("ім");
    let table = if soft { SOFT } else { HARD };
    let &(_, gender, case) = table.iter().find(|f| word.ends_with(f.0))?;
    Some(put(phrase, at, word, &hcolor_uk(seen, gender, case)?))
}

/// The gender and case of `word`, if it is a form of the adjective of `stem`.
fn adjective_form(word: &str, stem: &str) -> Option<(UkGender, Case)> {
    let end = word.to_lowercase().strip_prefix(stem)?.to_string();
    let table = if stem == "син" { SOFT } else { HARD };
    table.iter().find(|f| f.0 == end).map(|f| (f.1, f.2))
}

fn noun_case(word: &str, stem: &str) -> Option<Case> {
    let end = word.to_lowercase().strip_prefix(stem)?.to_string();
    NOUN.iter().find(|n| n.0 == end).map(|n| n.1)
}

/// `line` with the color `seen` for the first word that names `truth`.
pub(super) fn color_in_line<'l>(line: &'l str, truth: &str, seen: &str) -> Cow<'l, str> {
    for (_, stem) in COLOR_STEMS.iter().filter(|s| s.0 == truth) {
        for (at, word) in words(line) {
            let form = adjective_form(word, stem);
            if let Some(new) = form.and_then(|(g, c)| hcolor_uk(seen, g, c)) {
                return put(line, at, word, &new).into();
            }
        }
    }
    line.into()
}

/// `line` with the liquid `seen` for the first word that names `truth`.
pub(super) fn liquid_in_line<'l>(line: &'l str, truth: &str, seen: &str) -> Cow<'l, str> {
    // hot water has a name of its own, "окріп", which no stem of water's finds
    if truth == "water" {
        if let Some((at, word)) = words(line).find(|w| w.1 == "окропу") {
            if let Some(new) = liquid(seen, Case::Genitive) {
                return put(line, at, word, &new).into();
            }
        }
    }
    for (_, stem) in LIQUID_STEMS.iter().filter(|s| s.0 == truth) {
        for (at, word) in words(line) {
            let new = noun_case(word, stem).and_then(|case| liquid(seen, case));
            if let Some(new) = new {
                return put(line, at, word, &new).into();
            }
        }
    }
    line.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_imagined_color_takes_the_true_ones_gender_and_case() {
        let line = "Вас оточує чорне сяйво.";
        let seen = hcolor_uk("ultraviolet", UkGender::Neuter, Case::Nominative).unwrap();
        assert_eq!(
            color_in_line(line, "black", "ultraviolet"),
            line.replace("чорне", &seen)
        );
        let seen = hcolor_uk("ultraviolet", UkGender::Masculine, Case::Instrumental).unwrap();
        assert_eq!(color_word("синім", "ultraviolet"), Some(seen.clone()));
        assert_eq!(
            color_word("червоний колір", "ultraviolet"),
            hcolor_uk("ultraviolet", UkGender::Masculine, Case::Nominative)
                .map(|w| format!("{w} колір"))
        );
        assert_eq!(
            color_in_line("Чорним!", "black", "ultraviolet"),
            format!("{}!", capitalize_first(&seen))
        );
    }

    #[test]
    fn the_imagined_liquid_takes_the_true_ones_case() {
        let noun = hliquid_uk("yoghurt").unwrap();
        let line = "Ви робите ковток холодної води.";
        let seen = line.replace("води", noun.form(Case::Genitive));
        assert_eq!(liquid_in_line(line, "water", "yoghurt"), seen);
        assert_eq!(
            liquid_word("кислотою", "yoghurt").as_deref(),
            Some(noun.form(Case::Instrumental))
        );
        // a pool is not its water
        assert_eq!(liquid_in_line("водойму", "water", "yoghurt"), "водойму");
    }
}
