//! The Ukrainian cases of the body parts of C polyself.c `mbodypart`, found by
//! C's English word (`body_part(part)`), in both numbers: a line asks for the
//! plural where C calls `makeplural`.

use crate::imagined::{adjective, nth_form, row, Case, UkGender};

static BODY_PARTS: &str = include_str!("../data/body_parts.uk.tsv");

/// A part of a body.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BodyPart {
    /// What agrees with its singular.
    pub gender: UkGender,
    singular: &'static str,
    plural: &'static str,
}

impl BodyPart {
    /// One of it, in `case`.
    pub fn singular(self, case: Case) -> &'static str {
        nth_form(self.singular, case as usize)
    }

    /// Several, in `case`.
    pub fn plural(self, case: Case) -> &'static str {
        nth_form(self.plural, case as usize)
    }
}

/// C's names of the parts in the table.
pub(crate) fn body_part_names() -> impl Iterator<Item = &'static str> {
    let rows = BODY_PARTS.lines().filter(|row| !row.starts_with('#'));
    rows.filter_map(|row| Some(row.split_once('\t')?.0))
}

/// The forms of the part C calls `en`; `None` for a predicate.
pub fn body_part_uk(en: &str) -> Option<BodyPart> {
    let (code, forms) = row(BODY_PARTS, en)?.split_once('\t')?;
    let gender = UkGender::from_code(code)?;
    let (singular, plural) = forms.split_once('\t')?;
    Some(BodyPart {
        gender,
        singular,
        plural,
    })
}

/// C's `LIGHT_HEADED` column, which is no part but a state ("light headed",
/// "viscous"): an adjective that agrees with the hero.
pub fn body_state_uk(en: &str, gender: UkGender, case: Case) -> Option<String> {
    let word = row(BODY_PARTS, en)?.strip_prefix("adj\t")?;
    Some(adjective(word, gender, case))
}
