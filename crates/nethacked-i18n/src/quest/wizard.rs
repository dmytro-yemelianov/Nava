//! The Wizard of Yendor's insults and curses (C wizard.c `random_insult[]`,
//! `random_malediction[]`) in Ukrainian, each insult in the vocative.

/// (C's word, the vocative).
#[rustfmt::skip]
const INSULTS: &[(&str, &str)] = &[
    ("antic", "посміховисько"), ("blackguard", "мерзото"), ("caitiff", "жалюгідна тварюко"),
    ("chucklehead", "дурна макітро"), ("coistrel", "лакейська душо"), ("craven", "мокра курко"), ("cretin", "тупе одоробло"),
    ("cur", "псяко"), ("dastard", "підла душо"), ("demon fodder", "поживо для демонів"),
    ("dimwit", "курячий мозку"), ("dolt", "довбне"), ("fool", "дурна голово"), ("footpad", "харцизяко"),
    ("imbecile", "безмозка істото"), ("knave", "шельмо"), ("maledict", "проклята душо"),
    ("miscreant", "лиходійська пико"), ("niddering", "нікчемо"), ("poltroon", "боягузлива шкуро"),
    ("rattlepate", "пустомеле"), ("reprobate", "пропаще створіння"), ("scapegrace", "ледащо"),
    ("varlet", "наволоче"), ("villein", "хамове насіння"), ("wittol", "рогата голово"), ("worm", "хробаче"),
    ("wretch", "нещасна душо"),
];

/// (C's words before the insult, the Ukrainian).
#[rustfmt::skip]
const MALEDICTIONS: &[(&str, &str)] = &[
    ("Hell shall soon claim thy remains,", "Пекло скоро забере твої рештки,"),
    ("I chortle at thee, thou pathetic", "Я регочу з твого убозтва,"),
    ("Prepare to die, thou", "Готуйся до смерті,"),
    ("Resistance is useless,", "Опір марний,"),
    ("Surrender or die, thou", "Здавайся або помри,"),
    ("There shall be no mercy, thou", "Пощади не буде,"),
    ("Thou shalt repent of thy cunning,", "Ти ще пошкодуєш про свої хитрощі,"),
    ("Thou art as a flea to me,", "Ти для мене — мов блоха,"),
    ("Thou art doomed,", "Тебе приречено,"),
    ("Thy fate is sealed,", "Твою долю вирішено,"),
    ("Verily, thou shalt be one dead", "Воістину, бути тобі мерцем,"),
];

fn find(table: &[(&str, &'static str)], en: &str) -> Option<&'static str> {
    table.iter().find(|row| row.0 == en).map(|row| row.1)
}

/// The vocative of C's insult `en`.
pub fn insult_uk(en: &str) -> Option<&'static str> {
    find(INSULTS, en)
}

/// The Ukrainian of C's malediction `en`.
pub fn malediction_uk(en: &str) -> Option<&'static str> {
    find(MALEDICTIONS, en)
}

#[cfg(test)]
mod tests {
    use super::*;
    use nethacked_data::attack_tables::{RANDOM_INSULT, RANDOM_MALEDICTION};

    // C: wizard.c cuss
    #[test]
    fn every_insult_and_malediction_has_a_ukrainian_form() {
        for insult in RANDOM_INSULT {
            assert!(insult_uk(insult).is_some(), "{insult}");
        }
        for malediction in RANDOM_MALEDICTION {
            assert!(malediction_uk(malediction).is_some(), "{malediction}");
        }
    }
}
