//! The chronicle's page in Ukrainian; the engine's lines stay English.

use nethacked_i18n::Messages;
use nethacked_types::Locale;

fn shown(en: &str, female: bool) -> String {
    Messages::chronicle_line(en, female, Locale::Uk)
}

#[test]
fn the_chronicle_is_shown_in_ukrainian() {
    let lines = [
        (
            "Kenji the lawful female human Samurai entered the dungeon",
            "Kenji, самурай (праведний світогляд, жінка, людина), увійшла у підземелля",
        ),
        ("killed for the first time", "уперше когось убила"),
        (
            "entered level 2, the Gnomish Mines",
            "увійшла на рівень 2 (Гном'ячі Копальні)",
        ),
        (
            "made her first wish - \"rock\"",
            "загадала перше бажання: \"rock\"",
        ),
        ("genocided newts", "винищила тритонів"),
        ("killed the Oracle", "убила Оракула"),
        ("Medusa has been killed", "Медуза загинула"),
        (
            "Lord Carnarvon has expelled you from the quest",
            "Лорд Карнарвон вигнав вас із завдання",
        ),
        ("something of no known shape", "something of no known shape"),
    ];
    for (en, uk) in lines {
        assert_eq!(shown(en, true), uk, "{en}");
        assert_eq!(Messages::chronicle_line(en, true, Locale::En), en);
    }
    assert_eq!(shown("ascended", false), "вознісся");
}

/// One line of every shape the engine writes; `own` is what stays in it as
/// written: a name the player typed, or one that has no Ukrainian.
const SHAPES: &[(&str, &[&str])] = &[
    ("acquired the Bell of Opening", &[]),
    ("entered Gehennom", &[]),
    ("acquired the Candelabrum of Invocation", &[]),
    ("acquired the Book of the Dead", &[]),
    ("performed the invocation", &[]),
    ("acquired The Amulet of Yendor", &[]),
    ("entered the Elemental Planes", &[]),
    ("entered the Astral Plane", &[]),
    ("ascended", &[]),
    ("killed Medusa", &[]),
    ("entered the Gnomish Mines", &[]),
    ("reached Mine Town", &[]),
    ("entered a shop", &[]),
    ("entered a temple", &[]),
    ("consulted the Oracle", &[]),
    ("read a Discworld novel", &[]),
    ("entered Sokoban", &[]),
    ("entered the Bigroom", &[]),
    ("learned castle drawbridge's tune", &[]),
    ("killed for the first time", &[]),
    ("declined to perform genocide", &[]),
    ("declined to perform class genocide", &[]),
    ("declined to make a wish", &[]),
    ("lost all experience", &[]),
    ("was given Excalibur by the Lady of the Lake", &[]),
    (
        "was denied Excalibur!  The Lady of the Lake has deemed him unworthy",
        &[],
    ),
    (
        "was denied Excalibur!  The Lady of the Lake has deemed her unworthy",
        &[],
    ),
    ("ate for the first time (spinach)", &[]),
    (
        "Bo the neutral male gnomish Healer entered the dungeon",
        &["Bo"],
    ),
    ("entered level 3, the Dungeons of Doom", &[]),
    ("entered Home 1, the Quest", &[]),
    ("entered Plane of Water", &[]),
    ("entered Fort Ludios", &[]),
    ("acquired the Mines' End luckstone", &[]),
    ("acquired the Sokoban bag of holding", &[]),
    ("attained the rank of Hatamoto (level 3)", &[]),
    ("completed 1st Sokoban level", &[]),
    ("permanently converted to chaotic", &[]),
    ("used a helm to turn neutral", &[]),
    ("lost experience level 4", &[]),
    ("became experience level 5 as a new woman", &[]),
    ("became literate by reading a scroll", &[]),
    ("became literate by reading a fortune cookie", &[]),
    (
        "became literate by reading the fortune inside a cookie",
        &[],
    ),
    ("became literate by reading a coin's engravings", &[]),
    ("became literate by reading a book", &[]),
    ("became literate by reading a T-shirt", &[]),
    ("became literate by reading an apron", &[]),
    ("became literate by writing a spellbook", &[]),
    ("became literate by writing a scroll", &[]),
    ("became literate by deciphering a scroll label", &[]),
    ("became literate by engraving \"Elbereth\"", &["Elbereth"]),
    ("became literate by naming Sting", &["Sting"]),
    ("rejected atheism by turning undead", &[]),
    ("rejected atheism with a prayer", &[]),
    (
        "rejected atheism by offering a newt corpse on an altar of Raijin",
        &[],
    ),
    (
        "changed form for the first time by mimicking an orange",
        &[],
    ),
    (
        "changed form for the first time by mimicking a pile of gold",
        &[],
    ),
    ("changed form for the first time, becoming a newt", &[]),
    ("changed form for the first time", &[]),
    ("polymorphed into a female newt", &[]),
    ("transformed into a jackal", &[]),
    ("killed the Wizard of Yendor (2nd time)", &[]),
    ("destroyed Vlad the Impaler", &[]),
    ("killed Izchak, the lighting store proprietor", &["Izchak"]),
    (
        "Izchak, the lighting store proprietor, has been killed",
        &["Izchak"],
    ),
    ("Vlad the Impaler has been destroyed", &[]),
    (
        "hit with a wielded weapon (long sword) for the first time",
        &[],
    ),
    (
        "hit with a wielded weapon (cursed dagger named Sting) for the first time",
        &["Sting"],
    ),
    ("found Excalibur", &[]),
    ("found The Magic Mirror of Merlin in a shop", &[]),
    ("found The Magic Mirror of Merlin on the floor", &[]),
    ("found The Magic Mirror of Merlin in a container", &[]),
    ("found The Magic Mirror of Merlin carried by a monster", &[]),
    ("chose a long sword to be named \"Sting\"", &["Sting"]),
    ("obtained her first pet (a kitten)", &[]),
    ("was crowned \"The Hand of Elbereth\" by Tyr", &[]),
    ("became Raijin's Envoy of Balance", &[]),
    ("was chosen to steal souls for the Glory of Anhur", &[]),
    ("was chosen to take lives for the Glory of Set", &[]),
    ("had her wielded long sword transformed into Excalibur", &[]),
    ("was bestowed with Excalibur", &[]),
    ("was bestowed with Excalibur by Tyr", &[]),
    ("polymorphed her first item", &[]),
    ("polymorphed his first object", &[]),
    (
        "stole 40 zorkmids worth of merchandise from Izchak's lighting store",
        &["Izchak"],
    ),
    ("ate for the first time - newt", &[]),
    ("ate for the first time (food ration)", &[]),
    ("consumed animal products (newt) for the first time", &[]),
    ("tasted meat (newt) for the first time", &[]),
    (
        "tasted meat by-products for the first time, by eating a tripe ration",
        &[],
    ),
    ("made her first wish - \"rock\", got \"rock\"", &["rock"]),
    ("made her first artifact wish - \"rock\"", &["rock"]),
    ("made an artifact wish - \"rock\"", &["rock"]),
    ("made a wish - \"rock\"", &["rock"]),
    ("wish failed for \"rock\"", &["rock"]),
    ("performed her first genocide (newts)", &[]),
    ("performed her first genocide (class L)", &["L"]),
    ("genocided jackals", &[]),
    ("genocided class @", &[]),
    ("averted death (killed by a newt)", &[]),
    (
        "Norn has granted access to proceed deeper into the quest",
        &[],
    ),
    ("the Grand Master has expelled you from the quest", &[]),
    ("bribed Asmodeus with 500 zorkmids for safe passage", &[]),
    ("just blew up her bag of holding", &[]),
    ("just blew up her bag of holding via tipping", &[]),
    ("murdered her faithful kitten", &[]),
    ("murdered Fido, her faithful little dog", &["Fido"]),
];

#[test]
fn every_line_the_engine_writes_is_ukrainian() {
    let english = |(en, own): &&(&str, &[&str])| {
        let mut uk = shown(en, true);
        for word in *own {
            uk = uk.replace(word, "");
        }
        uk.chars().any(|c| c.is_ascii_alphabetic())
    };
    let left: Vec<String> = SHAPES
        .iter()
        .filter(english)
        .map(|(en, _)| format!("{en} => {}", shown(en, true)))
        .collect();
    assert_eq!(left, Vec::<String>::new());
    for (en, _) in SHAPES {
        println!("{en} => {} / {}", shown(en, false), shown(en, true));
    }
}

#[test]
fn a_hero_page_agrees_with_her_and_her_goddess() {
    assert!(Messages::is_goddess("Amaterasu Omikami"));
    assert!(!Messages::is_goddess("Raijin"));
    assert_eq!(Messages::of_a_woman("праведний"), "праведна");
    assert_eq!(Messages::wielded_uk("long sword"), "довгий меч");
    assert_eq!(Messages::wielded_uk("club"), "кийок");
    assert_eq!(Messages::wielded_uk("polearm"), "древкову зброю");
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
