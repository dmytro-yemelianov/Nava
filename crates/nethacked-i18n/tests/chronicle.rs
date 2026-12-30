//! The chronicle's page in Ukrainian; the engine's lines stay English.

use nethacked_i18n::Messages;
use nethacked_types::Locale;

#[test]
fn the_chronicle_is_shown_in_ukrainian() {
    let lines = [
        (
            "Kenji the lawful female human Samurai entered the dungeon",
            "Kenji, самурай (праведний світогляд, жінка, людина): вхід у підземелля",
        ),
        ("killed for the first time", "уперше когось убито"),
        (
            "became literate by engraving \"Elbereth\"",
            "перший досвід грамоти: напис \"Elbereth\"",
        ),
        ("entered the Gnomish Mines", "вхід у Гном'ячі Копальні"),
        (
            "entered level 2, the Gnomish Mines",
            "вхід: рівень 2, Гном'ячі Копальні",
        ),
        ("made his first wish - \"rock\"", "перше бажання: \"rock\""),
        ("genocided newts", "винищено: newts"),
        ("something of no known shape", "something of no known shape"),
    ];
    for (en, uk) in lines {
        assert_eq!(Messages::chronicle_line(en, Locale::Uk), uk, "{en}");
        assert_eq!(Messages::chronicle_line(en, Locale::En), en);
    }
}

#[test]
fn a_hero_page_agrees_with_her_and_her_goddess() {
    assert!(Messages::is_goddess("Amaterasu Omikami"));
    assert!(!Messages::is_goddess("Raijin"));
    assert_eq!(Messages::of_a_woman("праведний"), "праведна");
    assert_eq!(Messages::wielded_uk("long sword"), "довгий меч");
    assert_eq!(Messages::wielded_uk("club"), "кийок");
    assert_eq!(Messages::wielded_uk("polearm"), "держакову зброю");
    assert_eq!(Messages::setopt_cmd(Locale::Uk), "'#optionsfull' чи 'm O'");
}

#[test]
fn every_word_for_a_wielded_thing_is_ukrainian() {
    let words = [
        "dagger",
        "knife",
        "axe",
        "pick-axe",
        "short sword",
        "broadsword",
        "long sword",
        "two-handed sword",
        "saber",
        "club",
        "mace",
        "morning star",
        "flail",
        "hammer",
        "quarterstaff",
        "polearm",
        "spear",
        "trident",
        "lance",
        "bow",
        "sling",
        "crossbow",
        "dart",
        "shuriken",
        "boomerang",
        "whip",
        "unicorn horn",
        "arrow",
        "bolt",
        "stone",
        "gem",
        "mattock",
        "hook",
        "corpse",
        "tin",
        "egg",
        "statue",
        "boulder",
        "towel",
        "tin opener",
        "glob",
        "armor",
        "food",
        "tool",
        "wand",
    ];
    let latin = |w: &&str| {
        Messages::wielded_uk(w)
            .chars()
            .any(|c| c.is_ascii_alphabetic())
    };
    let english: Vec<&str> = words.into_iter().filter(latin).collect();
    assert_eq!(english, Vec::<&str>::new());
}
