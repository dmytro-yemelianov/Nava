//! The words of the chronicle's lines: the lines that are always the same, and
//! the names inside the others.

use nethacked_types::Locale;

use crate::imagined::{drawn_god_uk, Case};
use crate::quest::{name_forms, Gender, NameKind};
use crate::{declension, t_item, t_monster, Messages};

/// The lines with no name in them (insight.c `achieve_msg[]` and the rest):
/// the line, then what a man and what a woman did.
pub(super) const EXACT: &[(&str, &str, &str)] = &[
    (
        "acquired the Bell of Opening",
        "здобув Дзвін Відкриття",
        "здобула Дзвін Відкриття",
    ),
    ("entered Gehennom", "увійшов до Геєнни", "увійшла до Геєнни"),
    (
        "acquired the Candelabrum of Invocation",
        "здобув Свічник Поклику",
        "здобула Свічник Поклику",
    ),
    (
        "acquired the Book of the Dead",
        "здобув Книгу Мертвих",
        "здобула Книгу Мертвих",
    ),
    (
        "performed the invocation",
        "виконав ритуал заклику",
        "виконала ритуал заклику",
    ),
    (
        "acquired The Amulet of Yendor",
        "здобув Амулет Єндора",
        "здобула Амулет Єндора",
    ),
    (
        "entered the Elemental Planes",
        "увійшов до Стихійних Планів",
        "увійшла до Стихійних Планів",
    ),
    (
        "entered the Astral Plane",
        "увійшов на Астральний План",
        "увійшла на Астральний План",
    ),
    ("ascended", "вознісся", "вознеслася"),
    ("killed Medusa", "убив Медузу", "убила Медузу"),
    (
        "entered the Gnomish Mines",
        "увійшов до Гном'ячих Копалень",
        "увійшла до Гном'ячих Копалень",
    ),
    (
        "reached Mine Town",
        "дістався Копального Міста",
        "дісталася Копального Міста",
    ),
    (
        "entered a shop",
        "увійшов до крамниці",
        "увійшла до крамниці",
    ),
    ("entered a temple", "увійшов до храму", "увійшла до храму"),
    (
        "consulted the Oracle",
        "отримав пораду Оракула",
        "отримала пораду Оракула",
    ),
    (
        "read a Discworld novel",
        "прочитав роман про Дискосвіт",
        "прочитала роман про Дискосвіт",
    ),
    (
        "entered Sokoban",
        "увійшов до Сокобана",
        "увійшла до Сокобана",
    ),
    (
        "entered the Bigroom",
        "увійшов до Великої кімнати",
        "увійшла до Великої кімнати",
    ),
    (
        "learned castle drawbridge's tune",
        "вивчив мелодію замкового мосту",
        "вивчила мелодію замкового мосту",
    ),
    (
        "killed for the first time",
        "уперше когось убив",
        "уперше когось убила",
    ),
    (
        "declined to perform genocide",
        "відмовився від винищення",
        "відмовилася від винищення",
    ),
    (
        "declined to perform class genocide",
        "відмовився винищувати цілий клас",
        "відмовилася винищувати цілий клас",
    ),
    (
        "declined to make a wish",
        "відмовився загадати бажання",
        "відмовилася загадати бажання",
    ),
    (
        "lost all experience",
        "втратив весь досвід",
        "втратила весь досвід",
    ),
    (
        "was given Excalibur by the Lady of the Lake",
        "Володарка Озера вручила Екскалібур",
        "Володарка Озера вручила Екскалібур",
    ),
    (
        "was denied Excalibur!  The Lady of the Lake has deemed him unworthy",
        "Екскалібур не віддано!  Володарка Озера визнала героя негідним",
        "Екскалібур не віддано!  Володарка Озера визнала героя негідним",
    ),
    (
        "was denied Excalibur!  The Lady of the Lake has deemed her unworthy",
        "Екскалібур не віддано!  Володарка Озера визнала героїню негідною",
        "Екскалібур не віддано!  Володарка Озера визнала героїню негідною",
    ),
    (
        "ate for the first time (spinach)",
        "уперше з'їв шпинат",
        "уперше з'їла шпинат",
    ),
];

/// A name of a thing, without its article: known items and species are
/// translated, an artifact's own name stays.
pub(super) fn thing(en: &str) -> String {
    let en = ["a ", "an ", "the ", "some "]
        .iter()
        .find_map(|a| en.strip_prefix(a))
        .unwrap_or(en);
    if let Some(rest) = en.strip_prefix("cursed ") {
        let name = thing(rest);
        return format!("{} {name}", declension::agreeing("проклятий", &name, false));
    }
    if let Some((what, own)) = en.split_once(" named ") {
        return format!("{} на ім'я {own}", thing(what));
    }
    match t_item(en, Locale::Uk) {
        uk if uk != en => uk,
        _ => t_monster(en, Locale::Uk),
    }
}

/// A monster's name after "the"; a given name stays.
pub(super) fn beast(en: &str) -> String {
    let en = ["a ", "an ", "the "]
        .iter()
        .find_map(|a| en.strip_prefix(a))
        .unwrap_or(en);
    t_monster(en, Locale::Uk)
}

pub(super) fn cased(name: &str, case: Case) -> String {
    declension::decline(name, case)
}

/// What the genocide of `en` took, "newts" or "class L", as the object of
/// "винищив"; a plural of no species stays.
pub(super) fn kinds(en: &str) -> String {
    if let Some(class) = en.strip_prefix("class ") {
        return format!("клас {class}");
    }
    let neutral = nethacked_data::PMNAMES.iter().flatten().flatten().copied();
    let mut names = nethacked_data::BESTIARY // static-ok: only names that the translation knows
        .iter()
        .map(|m| m.name)
        .chain(neutral);
    match names.find(|name| crate::grammar::makeplural(name) == en) {
        // the genitive plural, which the accusative of the living is
        Some(name) => declension::counted_form(5, &t_monster(name, Locale::Uk)),
        None => en.to_string(),
    }
}

/// A person of the quest by the name English calls him, without "the": the
/// Ukrainian name and whether it is a woman's.
pub(super) fn person(en: &str) -> Option<(String, bool)> {
    let en = en.strip_prefix("the ").unwrap_or(en);
    let forms = name_forms(NameKind::Person, en, None)?;
    let name = crate::capitalize_first(forms.singular[0]);
    Some((name, forms.gender == Gender::Feminine))
}

/// The words of a hero in the chronicle's first line.
pub(super) fn trait_of(word: &str) -> Option<&'static str> {
    Some(match word {
        "lawful" => "праведний світогляд",
        "neutral" => "нейтральний світогляд",
        "chaotic" => "хаотичний світогляд",
        "female" => "жінка",
        "male" => "чоловік",
        "human" => "людина",
        "elven" => "ельфійський рід",
        "dwarven" => "дворфський рід",
        "gnomish" => "гномський рід",
        "orcish" => "орчий рід",
        _ => return None,
    })
}

pub(super) fn dungeon(en: &str) -> String {
    let en_name = en.strip_prefix("the ").unwrap_or(en);
    let found = (0..9).find(|&n| {
        let name = Messages::dungeon_name(n, Locale::En);
        name.strip_prefix("The ").unwrap_or(name) == en_name
    });
    if let Some(n) = found {
        return Messages::dungeon_name(n, Locale::Uk).to_string();
    }
    let planes = (1..=5).map(|n| -n);
    let plane = planes
        .map(|n| (n, Messages::endgame_level_name(n, Locale::En)))
        .find(|(_, name)| name == en_name);
    match plane {
        Some((n, _)) => Messages::endgame_level_name(n, Locale::Uk),
        None => en.to_string(),
    }
}

/// How she first read or wrote.
pub(super) fn literacy(by: &str) -> String {
    let exact = match by {
        "reading a fortune cookie" | "reading the fortune inside a cookie" => {
            "прочитавши записку з печива"
        }
        "reading a scroll" => "прочитавши сувій",
        "reading a book" => "прочитавши книгу",
        "reading a coin's engravings" => "прочитавши написи на монеті",
        "reading a T-shirt" => "прочитавши напис на футболці",
        "reading an apron" => "прочитавши напис на фартуху",
        "reading a dunce cap" => "прочитавши напис на ковпаку тупиці",
        "reading a cornuthaum" => "прочитавши напис на корнутаумі",
        "reading a credit card" => "прочитавши кредитну картку",
        "reading a magic marker" => "прочитавши напис на маркері",
        "reading the divine signature of Odin" => "прочитавши божественний підпис Одіна",
        "reading a candy bar wrapper" => "прочитавши обгортку від батончика",
        "writing a spellbook" => "написавши книгу заклять",
        "writing a scroll" => "написавши сувій",
        "deciphering a scroll label" => "розшифрувавши назву сувою",
        _ => "",
    };
    if !exact.is_empty() {
        return exact.into();
    }
    if let Some(text) = by.strip_prefix("engraving ") {
        return format!("зробивши напис {text}");
    }
    if let Some(name) = by.strip_prefix("naming ") {
        return format!("давши назву ({name})");
    }
    match by.strip_prefix("reading ") {
        Some(title) => format!("прочитавши: {title}"),
        None => by.to_string(),
    }
}

/// How she turned to a god.
pub(super) fn turned(how: &str) -> String {
    match how {
        "by turning undead" => return "вигнання нежиті".into(),
        "with a prayer" => return "молитва".into(),
        _ => {}
    }
    if let Some((what, god)) = how
        .strip_prefix("by offering ")
        .and_then(|r| r.split_once(" on an altar of "))
    {
        let god = drawn_god_uk(god, Case::Genitive);
        return format!("жертва на вівтарі {god}: {}", thing(what));
    }
    match how.strip_prefix("by consulting with ") {
        Some(who) => format!("порада {}", clergy(who)),
        None => how.to_string(),
    }
}

/// " by mimicking an orange", ", becoming a newt".
pub(super) fn reshaped(how: &str) -> String {
    match how {
        " by mimicking an orange" => ": тепер це апельсин".into(),
        " by mimicking a pile of gold" => ": тепер це купа золота".into(),
        _ => match how.strip_prefix(", becoming ") {
            Some(into) => format!(": тепер це {}", form(into)),
            None => how.to_string(),
        },
    }
}

/// "a newt", "a female Ronin", "a woman".
pub(super) fn form(en: &str) -> String {
    let en = ["a ", "an "]
        .iter()
        .find_map(|a| en.strip_prefix(a))
        .unwrap_or(en);
    match en {
        "man" => return "чоловік".into(),
        "woman" => return "жінка".into(),
        _ => {}
    }
    let (female, en) = match (en.strip_prefix("female "), en.strip_prefix("male ")) {
        (Some(rest), _) => (Some(true), rest),
        (None, Some(rest)) => (Some(false), rest),
        (None, None) => (None, en),
    };
    let rank = Messages::rank_title_by(en, female == Some(true), Locale::Uk);
    let name = match rank == en {
        true => t_monster(&en.to_lowercase(), Locale::Uk),
        false => rank.to_lowercase(),
    };
    match female {
        Some(true) => format!("{name} (жін.)"),
        Some(false) => format!("{name} (чол.)"),
        None => name,
    }
}

/// `"rock", got "rock"`.
pub(super) fn got(wish: &str) -> String {
    wish.replace("\", got \"", "\", отримано \"")
}

/// "the priest of Tyr" as the one whose counsel it was.
fn clergy(en: &str) -> String {
    let en = en.strip_prefix("the ").unwrap_or(en);
    let Some((rank, god)) = en.split_once(" of ") else {
        return format!("жерця ({en})");
    };
    let rank = match rank {
        "priestess" => "жриці",
        "high priest" => "верховного жерця",
        "high priestess" => "верховної жриці",
        _ => "жерця",
    };
    format!("{rank} {}", drawn_god_uk(god, Case::Genitive))
}

/// What she chewed through (hack.c `still_chewing`).
pub(super) fn chewed(through: &str) -> &str {
    match through {
        "a boulder" => "валун",
        "a tree" => "дерево",
        "rock" => "камінь",
        "iron bars" => "залізні ґрати",
        "a door" => "двері",
        other => other,
    }
}
