//! The chronicle in Ukrainian. The engine keeps and saves C's English lines,
//! which the log files tell too; the page translates them as it shows them. A
//! line of no known shape stays as it is. A past tense would need the hero's
//! sex, so a deed is told in "-но", "-то" or as a noun.

use nethacked_types::Locale;

use crate::imagined::{drawn_god_uk, Case};
use crate::{t_item, t_monster, Messages};

mod words;

use words::{beast, cased, thing, EXACT};

impl Messages {
    /// A line of the chronicle as the page shows it.
    pub fn chronicle_line(text: &str, locale: Locale) -> String {
        match locale {
            Locale::En => text.to_string(),
            Locale::Uk => told(text).unwrap_or_else(|| text.to_string()),
        }
    }
}

fn told(text: &str) -> Option<String> {
    if let Some((_, uk)) = EXACT.iter().find(|(en, _)| *en == text) {
        return Some((*uk).to_string());
    }
    deed(text)
        .or_else(|| gift(text))
        .or_else(|| wish(text))
        .or_else(|| slain(text))
}

/// What she did and reached.
fn deed(text: &str) -> Option<String> {
    let rest = |prefix: &str| text.strip_prefix(prefix);
    if let Some(who) = text.strip_suffix(" entered the dungeon") {
        return Some(newcomer(who));
    }
    if let Some(place) = rest("entered ") {
        return Some(format!("вхід: {}", level(place)));
    }
    if let Some(by) = rest("became literate by ") {
        return Some(format!("перший досвід грамоти: {}", words::literacy(by)));
    }
    if let Some(how) = rest("rejected atheism ") {
        return Some(format!("відмова від атеїзму: {}", words::turned(how)));
    }
    if let Some(how) = rest("changed form for the first time") {
        return Some(format!("перша зміна подоби{}", words::reshaped(how)));
    }
    if let Some(form) = rest("polymorphed into ").or_else(|| rest("transformed into ")) {
        return Some(format!("перетворення: {}", words::form(form)));
    }
    if let Some((level, form)) =
        rest("became experience level ").and_then(|r| r.split_once(" as a new "))
    {
        let form = words::form(form);
        return Some(format!("{level}-й рівень досвіду в новій подобі: {form}"));
    }
    if let Some(level) = rest("lost experience level ") {
        return Some(format!("втрачено {level}-й рівень досвіду"));
    }
    words::other(text)
}

/// "Kenji the lawful female human Samurai": her name and what she is.
fn newcomer(who: &str) -> String {
    let Some((name, what)) = who.split_once(" the ") else {
        return format!("{who}: вхід у підземелля");
    };
    let mut told: Vec<String> = Vec::new();
    let mut role: Vec<&str> = Vec::new();
    for word in what.split(' ') {
        match words::trait_of(word) {
            Some(uk) => told.push(uk.to_string()),
            None => role.push(word),
        }
    }
    let role = t_monster(&role.join(" ").to_lowercase(), Locale::Uk);
    format!("{name}, {role} ({}): вхід у підземелля", told.join(", "))
}

/// "level 2, the Gnomish Mines", "Home 1, the Quest", "Plane of Water".
fn level(place: &str) -> String {
    let (level, dungeon) = match place.split_once(", ") {
        Some((level, dungeon)) => (level, Some(words::dungeon(dungeon))),
        None => (place, None),
    };
    let level = match level.split_once(' ') {
        Some(("level", n)) => format!("рівень {n}"),
        Some(("Home", n)) => format!("Домівка {n}"),
        _ => words::dungeon(level),
    };
    match dungeon {
        Some(dungeon) => format!("{level}, {dungeon}"),
        None => level,
    }
}

/// What a god or a shop gave or lost her.
fn gift(text: &str) -> Option<String> {
    let god = |god: &str| drawn_god_uk(god, Case::Genitive);
    if let Some(with) = text.strip_prefix("was bestowed with ") {
        return Some(match with.split_once(" by ") {
            Some((name, by)) => format!("дарунок від божества {}: {}", god(by), thing(name)),
            None => format!("дарунок: {}", thing(with)),
        });
    }
    let crowned = "was crowned \"The Hand of Elbereth\" by ";
    if let Some(by) = text.strip_prefix(crowned) {
        return Some(format!("коронація «Рука Елберет» від божества {}", god(by)));
    }
    if let Some(name) = text.strip_prefix("became ") {
        let name = name.strip_suffix(" Envoy of Balance")?;
        let name = name
            .strip_suffix("'s")
            .or_else(|| name.strip_suffix('\''))?;
        return Some(format!("звання Посланця Рівноваги божества {}", god(name)));
    }
    let chosen = text.strip_prefix("was chosen to ")?;
    let (what, by) = chosen.split_once(" for the Glory of ")?;
    let what = match what {
        "steal souls" => "красти душі",
        _ => "забирати життя",
    };
    Some(format!("обрано {what} на славу божества {}", god(by)))
}

/// A wish: what she typed stays as typed.
fn wish(text: &str) -> Option<String> {
    if let Some(wish) = text.strip_prefix("wish failed for ") {
        return Some(format!("бажання не здійснилося: {}", words::got(wish)));
    }
    let (made, wish) = text.strip_prefix("made ")?.split_once(" wish - ")?;
    let first = made.ends_with("first") || made.ends_with("first artifact");
    let artifact = made.ends_with("artifact");
    let what = match (first, artifact) {
        (true, true) => "перше бажання артефакту",
        (true, false) => "перше бажання",
        (false, true) => "бажання артефакту",
        (false, false) => "бажання",
    };
    Some(format!("{what}: {}", words::got(wish)))
}

/// A death the chronicle tells of, and what she lost by it.
fn slain(text: &str) -> Option<String> {
    let (line, time) = match text
        .strip_suffix(" time)")
        .and_then(|t| t.rsplit_once(" ("))
    {
        Some((line, nth)) => {
            let n = nth.trim_end_matches(char::is_alphabetic);
            (line, format!(" ({n}-й раз)"))
        }
        None => (text, String::new()),
    };
    for (en, uk) in [("killed", "убито"), ("destroyed", "знищено")] {
        let done = line.strip_suffix(&format!(" has been {en}"));
        let done = done.or_else(|| line.strip_prefix(&format!("{en} ")));
        if let Some(who) = done {
            return Some(format!("{uk}: {}{time}", victim(who)));
        }
    }
    if let Some(death) = text.strip_prefix("averted death (") {
        let death = death.strip_suffix(')')?;
        let death = Messages::killer_name(death, Locale::Uk);
        return Some(format!("смерті уникнуто ({death})"));
    }
    let (who, pet) = text.strip_prefix("murdered ")?.split_once(" faithful ")?;
    let pet = t_monster(pet, Locale::Uk);
    Some(match who.rsplit_once(", ") {
        Some((name, _)) => format!("убито вірного улюбленця: {pet} {name}"),
        None => format!("убито вірного улюбленця: {pet}"),
    })
}

/// "the newt", "Izchak, the lighting store proprietor".
fn victim(who: &str) -> String {
    let who = who.trim_end_matches(',');
    match who.split_once(", the ") {
        Some((name, shop)) => {
            let owner = match shop.ends_with("proprietrix") {
                true => "власниця крамниці",
                false => "власник крамниці",
            };
            format!("{}, {owner}", beast(name))
        }
        None => beast(who),
    }
}

/// An item in `case` after its English article.
fn item_in(en: &str, case: Case) -> String {
    cased(&t_item(en, Locale::Uk), case)
}
