//! The gods of the roles and Moloch in Ukrainian, which `halu_gname` draws
//! beside `hallu_gods[]`: in their cases.

use super::{hallu_god_uk, nth_form, Case, UkGender};
use nethacked_types::Locale;
use UkGender::{Feminine as F, Masculine as M};

/// (C's name, gender, the six cases); one form does not decline.
#[rustfmt::skip]
const GODS: &[(&str, UkGender, &str)] = &[
    ("Quetzalcoatl", M, "Кетцалькоатль,Кетцалькоатля,Кетцалькоатлю,Кетцалькоатля,Кетцалькоатлем,Кетцалькоатлі"),
    ("Camaxtli", M, "Камаштлі"),
    ("Huhetotl", M, "Уеуетотль,Уеуетотля,Уеуетотлю,Уеуетотля,Уеуетотлем,Уеуетотлі"),
    ("Mitra", M, "Мітра,Мітри,Мітрі,Мітру,Мітрою,Мітрі"),
    ("Crom", M, "Кром,Крома,Крому,Крома,Кромом,Кромі"),
    ("Set", M, "Сет,Сета,Сету,Сета,Сетом,Сеті"),
    ("Anu", M, "Ану"),
    ("Ishtar", F, "Іштар"),
    ("Anshar", M, "Аншар,Аншара,Аншару,Аншара,Аншаром,Аншарі"),
    ("Athena", F, "Афіна,Афіни,Афіні,Афіну,Афіною,Афіні"),
    ("Hermes", M, "Гермес,Гермеса,Гермесу,Гермеса,Гермесом,Гермесі"),
    ("Poseidon", M, "Посейдон,Посейдона,Посейдону,Посейдона,Посейдоном,Посейдоні"),
    ("Lugh", M, "Луґ,Луґа,Луґу,Луґа,Луґом,Луґові"),
    ("Brigit", F, "Бригіта,Бригіти,Бригіті,Бригіту,Бригітою,Бригіті"),
    ("Manannan Mac Lir", M, "Мананнан мак Лір,Мананнана мак Ліра,Мананнану мак Ліру,Мананнана мак Ліра,Мананнаном мак Ліром,Мананнані мак Лірі"),
    ("Shan Lai Ching", M, "Шань Лай Чін,Шань Лай Чіна,Шань Лай Чіну,Шань Лай Чіна,Шань Лай Чіном,Шань Лай Чіні"),
    ("Chih Sung-tzu", M, "Чи Сун-цзи"),
    ("Huan Ti", M, "Хуан-ді"),
    ("Issek", M, "Іссек,Іссека,Іссеку,Іссека,Іссеком,Іссеку"),
    ("Mog", M, "Мог,Мога,Могу,Мога,Могом,Могу"),
    ("Kos", M, "Кос,Коса,Косу,Коса,Косом,Косі"),
    ("Mercury", M, "Меркурій,Меркурія,Меркурію,Меркурія,Меркурієм,Меркурії"),
    ("Venus", F, "Венера,Венери,Венері,Венеру,Венерою,Венері"),
    ("Mars", M, "Марс,Марса,Марсу,Марса,Марсом,Марсі"),
    ("Amaterasu Omikami", F, "Аматерасу Омікамі"),
    ("Raijin", M, "Райдзін,Райдзіна,Райдзіну,Райдзіна,Райдзіном,Райдзіні"),
    ("Susanowo", M, "Сусаноо"),
    ("Blind Io", M, "Сліпий Іо,Сліпого Іо,Сліпому Іо,Сліпого Іо,Сліпим Іо,Сліпому Іо"),
    ("The Lady", F, "Пані"),
    ("Offler", M, "Оффлер,Оффлера,Оффлеру,Оффлера,Оффлером,Оффлері"),
    ("Tyr", M, "Тюр,Тюра,Тюрові,Тюра,Тюром,Тюрові"),
    ("Odin", M, "Одін,Одіна,Одіну,Одіна,Одіном,Одіні"),
    ("Loki", M, "Локі"),
    ("Ptah", M, "Птах,Птаха,Птаху,Птаха,Птахом,Птахові"),
    ("Thoth", M, "Тот,Тота,Тоту,Тота,Тотом,Тоті"),
    ("Anhur", M, "Анхур,Анхура,Анхуру,Анхура,Анхуром,Анхурі"),
    ("Moloch", M, "Молох,Молоха,Молохові,Молоха,Молохом,Молохові"),
];

/// The god `halu_gname` named, in `case`; a name of neither table stays.
pub fn drawn_god_uk(en: &str, case: Case) -> String {
    if let Some(noun) = hallu_god_uk(en) {
        return noun.form(case).to_string();
    }
    match GODS.iter().find(|row| row.0 == en) {
        Some(&(_, _, forms)) => nth_form(forms, case as usize).to_string(),
        None => en.to_string(),
    }
}

/// Which of `[masculine, feminine, neuter, plural]` agrees with the god.
pub(crate) fn of_god<'a>(en: &str, [m, f, n, pl]: [&'a str; 4]) -> &'a str {
    let role = || GODS.iter().find(|row| row.0 == en).map(|row| row.1);
    match hallu_god_uk(en).map(|noun| noun.gender).or_else(role) {
        Some(F) => f,
        Some(UkGender::Neuter) => n,
        Some(UkGender::Plural) => pl,
        _ => m,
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
