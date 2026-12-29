//! The gods of the roles and Moloch in Ukrainian, which `halu_gname` draws
//! beside `hallu_gods[]`: the nominative and the genitive.

use super::{hallu_god_uk, Case};
use nethacked_types::Locale;

/// (C's name, nominative, genitive).
#[rustfmt::skip]
const GODS: &[(&str, &str, &str)] = &[
    ("Quetzalcoatl", "Кетцалькоатль", "Кетцалькоатля"),
    ("Camaxtli", "Камаштлі", "Камаштлі"),
    ("Huhetotl", "Уеуетотль", "Уеуетотля"),
    ("Mitra", "Мітра", "Мітри"),
    ("Crom", "Кром", "Крома"),
    ("Set", "Сет", "Сета"),
    ("Anu", "Ану", "Ану"),
    ("Ishtar", "Іштар", "Іштар"),
    ("Anshar", "Аншар", "Аншара"),
    ("Athena", "Афіна", "Афіни"),
    ("Hermes", "Гермес", "Гермеса"),
    ("Poseidon", "Посейдон", "Посейдона"),
    ("Lugh", "Луґ", "Луґа"),
    ("Brigit", "Бригіта", "Бригіти"),
    ("Manannan Mac Lir", "Мананнан мак Лір", "Мананнана мак Ліра"),
    ("Shan Lai Ching", "Шань Лай Чін", "Шань Лай Чіна"),
    ("Chih Sung-tzu", "Чи Сун-цзи", "Чи Сун-цзи"),
    ("Huan Ti", "Хуан-ді", "Хуан-ді"),
    ("Issek", "Іссек", "Іссека"),
    ("Mog", "Мог", "Мога"),
    ("Kos", "Кос", "Коса"),
    ("Mercury", "Меркурій", "Меркурія"),
    ("Venus", "Венера", "Венери"),
    ("Mars", "Марс", "Марса"),
    ("Amaterasu Omikami", "Аматерасу Омікамі", "Аматерасу Омікамі"),
    ("Raijin", "Райдзін", "Райдзіна"),
    ("Susanowo", "Сусаноо", "Сусаноо"),
    ("Blind Io", "Сліпий Іо", "Сліпого Іо"),
    ("The Lady", "Пані", "Пані"),
    ("Offler", "Оффлер", "Оффлера"),
    ("Tyr", "Тюр", "Тюра"),
    ("Odin", "Одін", "Одіна"),
    ("Loki", "Локі", "Локі"),
    ("Ptah", "Птах", "Птаха"),
    ("Thoth", "Тот", "Тота"),
    ("Anhur", "Анхур", "Анхура"),
    ("Moloch", "Молох", "Молоха"),
];

/// The god `halu_gname` named, nominative, genitive or the accusative of one
/// who is praised; a name of neither table stays as it is.
pub fn drawn_god_uk(en: &str, case: Case) -> String {
    if let Some(noun) = hallu_god_uk(en) {
        return noun.form(case).to_string();
    }
    let Some(&(_, nominative, genitive)) = GODS.iter().find(|row| row.0 == en) else {
        return en.to_string();
    };
    match case {
        Case::Genitive => genitive.to_string(),
        // an animate noun: the genitive's form, but "Мітру", "Венеру"
        Case::Accusative => match nominative.strip_suffix('а') {
            Some(stem) => format!("{stem}у"),
            None => genitive.to_string(),
        },
        _ => nominative.to_string(),
    }
}

/// The god a line of either language names: C's name in English, the
/// Ukrainian noun in `case` in Ukrainian.
pub(crate) fn god_in(god: &str, case: Case, locale: Locale) -> String {
    match locale {
        Locale::En => god.to_string(),
        Locale::Uk => drawn_god_uk(god, case),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nethacked_data::{pantheons::get_pantheon_for_role, ROLES}; // static-ok: a test over every role

    #[test]
    fn every_god_halu_gname_draws_has_a_ukrainian_name() {
        let roles = ROLES.iter(); // static-ok: a test over every role
        for role in roles {
            let gods = get_pantheon_for_role(role.id);
            for god in [gods.lawful.name, gods.neutral.name, gods.chaotic.name] {
                assert_ne!(drawn_god_uk(&god, Case::Genitive), god, "{god}");
            }
        }
        for god in nethacked_data::display_words::HALLU_GODS {
            assert_ne!(drawn_god_uk(god, Case::Genitive), *god, "{god}");
        }
        assert_eq!(drawn_god_uk("Moloch", Case::Nominative), "Молох");
        assert_eq!(drawn_god_uk("Venus", Case::Accusative), "Венеру");
        assert_eq!(drawn_god_uk("Crom", Case::Accusative), "Крома");
    }
}

#[cfg(test)]
mod drawn_names {
    use crate::{t_explain, t_monster, Locale};
    use nethacked_data::display_words::{BOGUSMONS, HALU_TRAPNAMES};

    #[test]
    fn imagined_traps_and_monsters_are_told_in_ukrainian() {
        for trap in HALU_TRAPNAMES {
            assert_ne!(t_explain(trap, Locale::Uk), *trap, "{trap}");
        }
        assert!(!BOGUSMONS.is_empty());
        assert_ne!(t_monster("jumbo shrimp", Locale::Uk), "jumbo shrimp");
    }
}
