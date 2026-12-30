//! The words of the chronicle's lines: the lines that are always the same, and
//! the names inside the others.

use nethacked_types::Locale;

use super::item_in;
use crate::imagined::{drawn_god_uk, Case};
use crate::{declension, t_item, t_monster, Messages};

/// The lines with no name in them (insight.c `achieve_msg[]` and the rest).
pub(super) const EXACT: &[(&str, &str)] = &[
    ("acquired the Bell of Opening", "здобуто Дзвін Відкриття"),
    ("entered Gehennom", "вхід у Геєнну"),
    (
        "acquired the Candelabrum of Invocation",
        "здобуто Канделябр Заклику",
    ),
    ("acquired the Book of the Dead", "здобуто Книгу Мертвих"),
    ("performed the invocation", "виконано ритуал заклику"),
    ("acquired The Amulet of Yendor", "здобуто Амулет Єндора"),
    ("entered the Elemental Planes", "вхід до Стихійних Планів"),
    ("entered the Astral Plane", "вхід на Астральний План"),
    ("ascended", "вознесіння"),
    ("killed Medusa", "убито Медузу"),
    ("entered the Gnomish Mines", "вхід у Гном'ячі Копальні"),
    ("reached Mine Town", "досягнуто Копального Міста"),
    ("entered a shop", "вхід до крамниці"),
    ("entered a temple", "вхід до храму"),
    ("consulted the Oracle", "отримано пораду Оракула"),
    ("read a Discworld novel", "прочитано роман про Дискосвіт"),
    ("entered Sokoban", "вхід у Сокобан"),
    ("entered the Bigroom", "вхід до Великої кімнати"),
    (
        "learned castle drawbridge's tune",
        "вивчено мелодію замкового мосту",
    ),
    ("killed for the first time", "уперше когось убито"),
    ("declined to perform genocide", "відмова від винищення"),
    (
        "declined to perform class genocide",
        "відмова від винищення цілого класу",
    ),
    ("declined to make a wish", "відмова загадати бажання"),
    ("lost all experience", "втрачено весь досвід"),
    (
        "was given Excalibur by the Lady of the Lake",
        "Володарка Озера вручила Екскалібур",
    ),
    (
        "was denied Excalibur!  The Lady of the Lake has deemed him unworthy",
        "Екскалібур не віддано!  Володарка Озера визнала героя негідним",
    ),
    (
        "was denied Excalibur!  The Lady of the Lake has deemed her unworthy",
        "Екскалібур не віддано!  Володарка Озера визнала героїню негідною",
    ),
    ("ate for the first time (spinach)", "перша їжа (шпинат)"),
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
        "dwarven" => "дворфійський рід",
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
            "читання записки з печива"
        }
        "reading a scroll" => "читання сувою",
        "reading a book" => "читання книги",
        "reading a coin's engravings" => "читання написів на монеті",
        "reading a T-shirt" => "читання напису на футболці",
        "reading an apron" => "читання напису на фартуху",
        "writing a spellbook" => "написання книги заклять",
        "writing a scroll" => "написання сувою",
        "deciphering a scroll label" => "розшифрування назви сувою",
        _ => "",
    };
    if !exact.is_empty() {
        return exact.into();
    }
    if let Some(text) = by.strip_prefix("engraving ") {
        return format!("напис {text}");
    }
    if let Some(name) = by.strip_prefix("naming ") {
        return format!("називання ({name})");
    }
    match by.strip_prefix("reading ") {
        Some(title) => format!("читання: {title}"),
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
        return format!("жертва на вівтарі божества {god}: {}", thing(what));
    }
    match how.strip_prefix("by consulting with ") {
        Some(who) => format!("порада жерця ({who})"),
        None => how.to_string(),
    }
}

/// " by mimicking an orange", ", becoming a newt".
pub(super) fn reshaped(how: &str) -> String {
    match how {
        " by mimicking an orange" => ": вдавано апельсин".into(),
        " by mimicking a pile of gold" => ": вдавано купу золота".into(),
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

/// The first of a kind, the genocides, the finds and the thefts.
pub(super) fn other(text: &str) -> Option<String> {
    let rest = |prefix: &str| text.strip_prefix(prefix);
    if let Some(title) = rest("attained the rank of ") {
        let (title, level) = title.strip_suffix(')')?.split_once(" (level ")?;
        let female = Messages::rank_title_by(title, false, Locale::Uk) == title;
        let title = Messages::rank_title_by(title, female, Locale::Uk);
        return Some(format!("здобуто звання «{title}» (рівень {level})"));
    }
    if let Some(prize) = rest("acquired the Mines' End ") {
        return Some(format!("здобуто скарб дна Копалень: {}", thing(prize)));
    }
    if let Some(prize) = rest("acquired the Sokoban ") {
        return Some(format!("здобуто нагороду Сокобана: {}", thing(prize)));
    }
    if let Some(n) = text.strip_suffix(" Sokoban level") {
        let n = n
            .strip_prefix("completed ")?
            .trim_end_matches(char::is_alphabetic);
        return Some(format!("пройдено {n}-й рівень Сокобана"));
    }
    if let Some(bag) = rest("just blew up ") {
        let how = match bag.ends_with(" via tipping") {
            true => " під час висипання",
            false => "",
        };
        return Some(format!("щойно підірвано бездонну торбу{how}"));
    }
    if let Some((_, first)) = rest("performed ").and_then(|r| r.split_once(" first genocide ")) {
        return Some(format!("перше винищення: {first}"));
    }
    if let Some(gone) = rest("genocided ") {
        return Some(format!("винищено: {gone}"));
    }
    if let Some((who, _)) = text.split_once(" has granted access to proceed deeper into the ") {
        return Some(format!("{who} дозволяє пройти далі в завданні"));
    }
    if let Some(who) = text.strip_suffix(" has expelled you from the quest") {
        return Some(format!("{who} виганяє вас із завдання"));
    }
    holdings(text)
}

/// What she came by, spent, spoiled or ate for the first time.
fn holdings(text: &str) -> Option<String> {
    let rest = |prefix: &str| text.strip_prefix(prefix);
    if let Some(found) = rest("found ") {
        let places = [
            (" in a shop", " (у крамниці)"),
            (" on the floor", " (на підлозі)"),
            (" in a container", " (у вмістищі)"),
            (" carried by a monster", " (у чудовиська)"),
        ];
        let split = places
            .iter()
            .find_map(|(en, uk)| Some((found.strip_suffix(en)?, *uk)));
        let (what, place) = split.unwrap_or((found, ""));
        return Some(format!("знайдено: {}{place}", thing(what)));
    }
    if let Some((what, own)) = rest("chose ").and_then(|r| r.split_once(" to be named ")) {
        return Some(format!("{} дістає ім'я {own}", thing(what)));
    }
    if let Some((_, sword)) = rest("had ").and_then(|r| r.split_once(" wielded ")) {
        let sword = sword.strip_suffix(" transformed into Excalibur")?;
        let sword = item_in(sword, Case::Nominative);
        return Some(format!("{sword} в руках стає Екскалібуром"));
    }
    if let Some(weapon) = rest("hit with a wielded weapon (") {
        let weapon = weapon.strip_suffix(") for the first time")?;
        return Some(format!("перший удар зброєю в руках ({})", thing(weapon)));
    }
    if let Some((demon, sum)) = rest("bribed ").and_then(|r| r.split_once(" with ")) {
        let n: i64 = sum.split(' ').next()?.parse().ok()?;
        let coins = crate::counts::uk_n(n, "зоркмід", "зоркміди", "зоркмідів");
        return Some(format!("хабар за безпечний прохід ({demon}): {coins}"));
    }
    if let Some((sum, from)) =
        rest("stole ").and_then(|r| r.split_once(" worth of merchandise from "))
    {
        let n: i64 = sum.split(' ').next()?.parse().ok()?;
        let coins = crate::counts::uk_n(n, "зоркмід", "зоркміди", "зоркмідів");
        let shk = from.split_once("' ").or_else(|| from.split_once("'s "))?.0;
        return Some(format!("крадіжка товару на {coins} (крамар {shk})"));
    }
    meals(text)
}

fn meals(text: &str) -> Option<String> {
    let rest = |prefix: &str| text.strip_prefix(prefix);
    if let Some(pet) = rest("obtained ").and_then(|r| r.split_once(" first pet (")) {
        return Some(format!(
            "перший улюбленець: {}",
            beast(pet.1.strip_suffix(')')?)
        ));
    }
    if text.starts_with("polymorphed ") && text.contains(" first ") {
        return Some("перше перетворення речі".into());
    }
    if let Some(food) = rest("ate for the first time - ") {
        return Some(format!("перша їжа: {}", thing(food)));
    }
    if let Some(food) = rest("ate for the first time (") {
        return Some(format!("перша їжа: {}", thing(food.strip_suffix(')')?)));
    }
    let kinds = [
        (
            "consumed animal products",
            "перший продукт тваринного походження",
        ),
        ("tasted meat by-products", "перші м'ясні субпродукти"),
        ("tasted meat", "перше м'ясо"),
    ];
    let (uk, how) = kinds.iter().find_map(|(en, uk)| Some((*uk, rest(en)?)))?;
    let food = match how.strip_prefix(" for the first time, by eating ") {
        Some(food) => food,
        None => how
            .strip_suffix(") for the first time")?
            .strip_prefix(" (")?,
    };
    Some(format!("{uk}: {}", thing(food)))
}
