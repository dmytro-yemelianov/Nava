//! The Ukrainian words for what a hallucinating hero is told: the colors
//! (C do_name.c `hcolors[]`), liquids (`hliquids[]`), gods (pray.c
//! `hallu_gods[]`), traps (trap.c `halu_trapnames[]`) and bogus monsters
//! (dat/bogusmon.txt).
//!
//! Each is found by the English word the engine drew. The tables stand in C's
//! order, row for row with `nethacked_data::display_words`.

mod body;
mod gods;
mod line;
mod word;

pub(crate) use body::agreeing_uk;
pub(crate) use body::{body_line, body_word, refusal_uk, ring_question_uk, your_part_uk};
pub use gods::drawn_god_uk;
pub(crate) use gods::god_in;
pub(crate) use gods::of_god;
pub use word::Imagined;

/// The case of a Ukrainian noun or adjective.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum Case {
    Nominative,
    Genitive,
    Dative,
    Accusative,
    Instrumental,
    Locative,
}

impl Case {
    /// Every case, in the order the tables list them.
    pub const ALL: [Case; 6] = [
        Case::Nominative,
        Case::Genitive,
        Case::Dative,
        Case::Accusative,
        Case::Instrumental,
        Case::Locative,
    ];
}

/// What an adjective or a verb agrees with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum UkGender {
    Masculine,
    Feminine,
    Neuter,
    Plural,
}

impl UkGender {
    pub(crate) fn from_code(code: &str) -> Option<Self> {
        match code {
            "m" => Some(Self::Masculine),
            "f" => Some(Self::Feminine),
            "n" => Some(Self::Neuter),
            "pl" => Some(Self::Plural),
            _ => None,
        }
    }
}

/// A liquid, a god or a trap: one number, all six cases.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Noun {
    /// What agrees with it.
    pub gender: UkGender,
    forms: &'static str,
}

impl Noun {
    /// Its form in `case`.
    pub fn form(self, case: Case) -> &'static str {
        nth_form(self.forms, case as usize)
    }
}

/// The forms a bogus monster has: those a line about a creature asks for.
/// The plural accusative of a creature is its plural genitive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum BogonForm {
    Nominative,
    Genitive,
    Accusative,
    NominativePlural,
    GenitivePlural,
}

/// A monster of dat/bogusmon.txt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bogon {
    /// What agrees with it in the singular.
    pub gender: UkGender,
    forms: &'static str,
}

impl Bogon {
    /// Its `form`.
    pub fn form(self, form: BogonForm) -> &'static str {
        nth_form(self.forms, form as usize)
    }
}

/// The `n`th of a comma list; a list of one does not decline.
pub(crate) fn nth_form(forms: &'static str, n: usize) -> &'static str {
    forms.split(',').nth(n).unwrap_or(forms)
}

/// The columns after `en` in an `english<TAB>...` table.
pub(crate) fn row(table: &'static str, en: &str) -> Option<&'static str> {
    table
        .lines()
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| line.split_once('\t'))
        .find(|(key, _)| *key == en)
        .map(|(_, rest)| rest)
}

fn gendered(table: &'static str, en: &str) -> Option<(UkGender, &'static str)> {
    let (code, forms) = row(table, en)?.split_once('\t')?;
    Some((UkGender::from_code(code)?, forms))
}

fn noun(table: &'static str, en: &str) -> Option<Noun> {
    gendered(table, en).map(|(gender, forms)| Noun { gender, forms })
}

static COLORS: &str = include_str!("../data/imagined/colors.uk.tsv");
static LIQUIDS: &str = include_str!("../data/imagined/liquids.uk.tsv");
static GODS: &str = include_str!("../data/imagined/gods.uk.tsv");
static TRAPS: &str = include_str!("../data/imagined/traps.uk.tsv");
static BOGONS: &str = include_str!("../data/imagined/bogusmons.uk.tsv");

/// A color of `hcolors[]`, agreeing with `gender` in `case`. The masculine
/// accusative is the inanimate one; for a creature ask for the genitive.
pub fn hcolor_uk(en: &str, gender: UkGender, case: Case) -> Option<String> {
    row(COLORS, en).map(|word| adjective(word, gender, case))
}

/// A liquid of `hliquids[]`.
pub fn hliquid_uk(en: &str) -> Option<Noun> {
    noun(LIQUIDS, en)
}

/// A god of `hallu_gods[]`. The gods of the roles and Moloch, which
/// `halu_gname` draws too, are not in this table.
pub fn hallu_god_uk(en: &str) -> Option<Noun> {
    noun(GODS, en)
}

/// A trap of `halu_trapnames[]`.
pub fn halu_trapname_uk(en: &str) -> Option<Noun> {
    noun(TRAPS, en)
}

/// A trap a hallucinating hero named, or the name as it is.
pub(crate) fn imagined_trap(en: &str, case: Case) -> String {
    halu_trapname_uk(en).map_or_else(|| en.into(), |noun| noun.form(case).into())
}

/// A bogus monster, by its line without the prefix code and the padding.
/// The real monsters `rndmonnam` draws are `t_monster`'s.
pub fn bogon_uk(en: &str) -> Option<Bogon> {
    gendered(BOGONS, en).map(|(gender, forms)| Bogon { gender, forms })
}

/// Decline an adjective given in the masculine nominative: the hard "-ий",
/// the soft "-ій" and the possessive "ваш", "наш"; any other word stays as it
/// is.
pub(crate) fn adjective(word: &str, gender: UkGender, case: Case) -> String {
    let soft = word.strip_suffix("ій");
    let possessive = matches!(word, "ваш" | "наш").then_some(word);
    let Some(stem) = word.strip_suffix("ий").or(soft).or(possessive) else {
        return word.into();
    };
    // nominative, genitive, dative, accusative, instrumental, locative
    let mut endings = match (gender, soft.is_some()) {
        (UkGender::Masculine, false) => ["ий", "ого", "ому", "ий", "им", "ому"],
        (UkGender::Feminine, false) => ["а", "ої", "ій", "у", "ою", "ій"],
        (UkGender::Neuter, false) => ["е", "ого", "ому", "е", "им", "ому"],
        (UkGender::Plural, false) => ["і", "их", "им", "і", "ими", "их"],
        (UkGender::Masculine, true) => ["ій", "ього", "ьому", "ій", "ім", "ьому"],
        (UkGender::Feminine, true) => ["я", "ьої", "ій", "ю", "ьою", "ій"],
        (UkGender::Neuter, true) => ["є", "ього", "ьому", "є", "ім", "ьому"],
        (UkGender::Plural, true) => ["і", "іх", "ім", "і", "іми", "іх"],
    };
    if possessive.is_some() && gender == UkGender::Masculine {
        (endings[0], endings[3]) = ("", "");
    }
    format!("{stem}{}", endings[case as usize])
}
