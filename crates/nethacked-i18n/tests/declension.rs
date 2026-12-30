//! The Ukrainian names in their cases.

use nethacked_i18n::declension::{counted, decline, known};
use nethacked_i18n::imagined::Case;
use nethacked_i18n::{t_item, t_monster};
use nethacked_types::Locale;

#[test]
fn every_monster_and_object_name_has_forms() {
    let monsters = nethacked_data::BESTIARY.iter().map(|m| m.name);
    let gendered = nethacked_data::PMNAMES.iter().flatten().flatten().copied();
    let monsters = monsters.chain(gendered).map(|n| t_monster(n, Locale::Uk));
    let items = nethacked_data::ITEM_CATALOG.iter();
    let items = items.map(|i| t_item(i.name, Locale::Uk));
    let mut missing: Vec<String> = monsters.chain(items).filter(|n| !known(n)).collect();
    missing.sort();
    missing.dedup();
    assert!(missing.is_empty(), "names with no forms: {missing:?}");
}

#[test]
fn a_name_is_said_in_its_case() {
    for (name, case, said) in [
        ("сітковий жук", Case::Accusative, "сіткового жука"),
        (
            "велетенський пацюк",
            Case::Accusative,
            "велетенського пацюка",
        ),
        ("койот", Case::Accusative, "койота"),
        ("скриня (замкнена)", Case::Accusative, "скриню (замкнена)"),
        (
            "світло-зелена книга заклять",
            Case::Accusative,
            "світло-зелену книгу заклять",
        ),
        ("Ваше кошеня", Case::Genitive, "Вашого кошеняти"),
        (
            "бідолаха пес на ім'я Пес",
            Case::Accusative,
            "бідолаху пса на ім'я Пес",
        ),
        (
            "труп (велетенський пацюк)",
            Case::Instrumental,
            "трупом (велетенський пацюк)",
        ),
        ("+1 довгий меч", Case::Genitive, "+1 довгого меча"),
        ("синя спора", Case::Accusative, "синю спору"),
        ("зілля під назвою X", Case::Genitive, "зілля під назвою X"),
        ("щось", Case::Genitive, "чогось"),
        ("Asidonhopo", Case::Accusative, "Asidonhopo"),
        (
            "Асідонхопо невидимий крамар",
            Case::Accusative,
            "Асідонхопо невидимий крамар",
        ),
    ] {
        assert_eq!(decline(name, case), said, "{name}");
    }
}

#[test]
fn a_name_agrees_with_its_number() {
    for (n, name, said) in [
        (1, "шакал", "1 шакал"),
        (3, "шакал", "3 шакали"),
        (7, "сітковий жук", "7 сіткових жуків"),
        (11, "тритон", "11 тритонів"),
        (22, "мураха", "22 мурахи"),
    ] {
        assert_eq!(counted(n, name), said);
    }
}
