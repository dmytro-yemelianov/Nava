//! The chronicle in Ukrainian. The engine keeps and saves C's English lines,
//! which the log files tell too; the page translates them as it shows them. A
//! line of no known shape stays as it is. What the hero did is told in the past
//! tense, by the sex she has when the page is shown.

use nethacked_types::Locale;

use crate::imagined::{drawn_god_uk, Case, UkGender};
use crate::{declension, t_monster, Messages};

mod holdings;
#[cfg(test)]
mod tests;
mod words;

use words::{beast, cased, dungeon, form, got, thing, EXACT};

/// Whose chronicle it is: what her verbs agree with.
#[derive(Clone, Copy)]
struct Hero {
    female: bool,
}

impl Hero {
    /// The masculine or the feminine of a word about her.
    fn v<'a>(self, male: &'a str, female: &'a str) -> &'a str {
        match self.female {
            true => female,
            false => male,
        }
    }

    /// A verb in the past tense whose "-в" is "-ла" for a woman.
    fn past(self, male: &str) -> String {
        match (self.female, male.strip_suffix('в')) {
            (true, Some(stem)) => format!("{stem}ла"),
            _ => male.to_string(),
        }
    }
}

impl Messages {
    /// A line of the chronicle as the page shows it; `female` is the hero's sex.
    pub fn chronicle_line(text: &str, female: bool, locale: Locale) -> String {
        match locale {
            Locale::En => text.to_string(),
            Locale::Uk => told(text, Hero { female }).unwrap_or_else(|| text.to_string()),
        }
    }
}

fn told(text: &str, hero: Hero) -> Option<String> {
    if let Some((_, male, female)) = EXACT.iter().find(|row| row.0 == text) {
        return Some(hero.v(male, female).to_string());
    }
    deed(text, hero)
        .or_else(|| gift(text, hero))
        .or_else(|| wish(text, hero))
        .or_else(|| slain(text, hero))
        .or_else(|| holdings::other(text, hero))
}

/// What she did and reached.
fn deed(text: &str, hero: Hero) -> Option<String> {
    let rest = |prefix: &str| text.strip_prefix(prefix);
    if let Some(who) = text.strip_suffix(" entered the dungeon") {
        return Some(newcomer(who, hero));
    }
    if let Some(place) = rest("entered ") {
        return Some(format!(
            "{} {}",
            hero.v("увійшов", "увійшла"),
            level(place)?
        ));
    }
    if let Some(by) = rest("became literate by ") {
        let by = words::literacy(by);
        return Some(format!("{} грамоту, {by}", hero.past("опанував")));
    }
    if let Some(how) = rest("rejected atheism ") {
        let how = words::turned(how);
        let left = hero.v("відмовився", "відмовилася");
        return Some(format!("{left} від атеїзму: {how}"));
    }
    if let Some(how) = rest("changed form for the first time") {
        let changed = hero.past("змінив");
        return Some(format!("уперше {changed} подобу{}", words::reshaped(how)));
    }
    if let Some(into) = rest("polymorphed into ").or_else(|| rest("transformed into ")) {
        let took = hero.v("набув", "набула");
        return Some(format!("{took} подоби: {}", form(into)));
    }
    if let Some((level, into)) =
        rest("became experience level ").and_then(|r| r.split_once(" as a new "))
    {
        let (rose, into) = (hero.v("досяг", "досягла"), form(into));
        return Some(format!(
            "{rose} {level}-го рівня досвіду в новій подобі: {into}"
        ));
    }
    for (en, verb) in [("regained ", "повернув"), ("gained ", "здобув")] {
        if let Some(level) = rest(en).and_then(|r| r.strip_prefix("experience level ")) {
            return Some(format!("{} {level}-й рівень досвіду", hero.past(verb)));
        }
    }
    if let Some(level) = rest("lost experience level ") {
        return Some(format!("{} {level}-й рівень досвіду", hero.past("втратив")));
    }
    let faith = |adj: &str| words::trait_of(adj).and_then(|uk| uk.strip_suffix(" світогляд"));
    if let Some(adj) = rest("permanently converted to ") {
        let changed = hero.past("змінив");
        return Some(format!("назавжди {changed} світогляд на {}", faith(adj)?));
    }
    if let Some(adj) = rest("used a helm to turn ") {
        let changed = hero.past("змінив");
        return Some(format!(
            "{changed} за допомогою шолома світогляд на {}",
            faith(adj)?
        ));
    }
    None
}

/// "Kenji the lawful female human Samurai": her name and what she is.
fn newcomer(who: &str, hero: Hero) -> String {
    let entered = hero.v("увійшов", "увійшла");
    let Some((name, what)) = who.split_once(" the ") else {
        return format!("{who} {entered} у підземелля");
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
    format!(
        "{name}, {role} ({}), {entered} у підземелля",
        told.join(", ")
    )
}

/// Where "level 2, the Gnomish Mines", "Home 1, the Quest" or "Plane of
/// Water" takes her.
fn level(place: &str) -> Option<String> {
    let (level, branch) = match place.split_once(", ") {
        Some((level, branch)) => (level, Some(dungeon(branch))),
        None => (place, None),
    };
    let branch = branch.map_or_else(String::new, |b| format!(" ({b})"));
    Some(match level.split_once(' ') {
        Some(("level", n)) => format!("на рівень {n}{branch}"),
        Some(("Home", n)) => format!("до Домівки {n}{branch}"),
        _ if level.ends_with("Fort Ludios") => "до Форту Лудіос".into(),
        _ => match dungeon(level) {
            plane if plane.starts_with("План ") => format!("на {plane}"),
            _ => return None,
        },
    })
}

/// What a god or a shop gave or lost her.
fn gift(text: &str, hero: Hero) -> Option<String> {
    let god = |god: &str| drawn_god_uk(god, Case::Genitive);
    let got = hero.past("отримав");
    if let Some(with) = text.strip_prefix("was bestowed with ") {
        return Some(match with.split_once(" by ") {
            Some((name, by)) => {
                let name = thing(name);
                format!("{got} дарунок від {}: {name}", god(by))
            }
            None => format!("{got} дарунок: {}", thing(with)),
        });
    }
    let crowned = "was crowned \"The Hand of Elbereth\" by ";
    if let Some(by) = text.strip_prefix(crowned) {
        let by = god(by);
        return Some(format!("{got} від {by} титул «Рука Ельберет»"));
    }
    if let Some(name) = text.strip_prefix("became ") {
        let name = name.strip_suffix(" Envoy of Balance")?;
        let name = name
            .strip_suffix("'s")
            .or_else(|| name.strip_suffix('\''))?;
        let name = god(name);
        return Some(format!("{got} звання Посланця Рівноваги {name}"));
    }
    let chosen = text.strip_prefix("was chosen to ")?;
    let (what, by) = chosen.split_once(" for the Glory of ")?;
    let what = match what {
        "steal souls" => "красти душі",
        _ => "забирати життя",
    };
    let chosen = hero.v("був обраний", "була обрана");
    Some(format!("{chosen} {what} на славу {}", god(by)))
}

/// A wish: what she typed stays as typed.
fn wish(text: &str, hero: Hero) -> Option<String> {
    if let Some(wish) = text.strip_prefix("wish failed for ") {
        return Some(format!("бажання не здійснилося: {}", got(wish)));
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
    let wished = hero.past("загадав");
    Some(format!("{wished} {what}: {}", got(wish)))
}

/// A death the chronicle tells of, and what she lost by it.
fn slain(text: &str, hero: Hero) -> Option<String> {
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
    for (en, deed) in [("killed", "убив"), ("destroyed", "знищив")] {
        if let Some(who) = line.strip_prefix(&format!("{en} ")) {
            let (name, owner) = victim(who);
            let name = cased(&name, Case::Accusative);
            let owner = owner.map_or_else(String::new, |o| format!(", {}", o.whom));
            return Some(format!("{} {name}{owner}{time}", hero.past(deed)));
        }
        if let Some(who) = line.strip_suffix(&format!(" has been {en}")) {
            return Some(format!("{}{time}", died(who, en == "destroyed")));
        }
    }
    if let Some(death) = text.strip_prefix("averted death (") {
        let death = death.strip_suffix(')')?;
        let prefix = |how| Messages::killed_by_prefix(how, Locale::En);
        let mut prefixes = (0..11).map(prefix);
        let name = prefixes
            .find_map(|p| death.strip_prefix(p))
            .unwrap_or(death);
        let said = Messages::killer_name(name, Locale::Uk);
        // a monster is told with its article, which `killer_name` does not know
        let name = if said == name { beast(name) } else { said };
        let escaped = hero.past("уникнув");
        return Some(format!("{escaped} смерті (причина: {name})"));
    }
    let (who, pet) = text.strip_prefix("murdered ")?.split_once(" faithful ")?;
    let pet = cased(&t_monster(pet, Locale::Uk), Case::Accusative);
    let name = who
        .rsplit_once(", ")
        .map_or_else(String::new, |(name, _)| format!(" на ім'я {name}"));
    let did = hero.past("убив");
    Some(format!("{did} свого вірного улюбленця: {pet}{name}"))
}

/// Who died by no hand of hers, in the gender of the name.
fn died(who: &str, destroyed: bool) -> String {
    let (name, owner) = victim(who);
    let gender = match &owner {
        Some(owner) => Some(owner.gender),
        None => declension::gender_of(&name),
    };
    let gender = gender.unwrap_or(UkGender::Masculine);
    let verb = match (destroyed, gender) {
        (true, _) => crate::imagined::adjective("знищений", gender, Case::Nominative),
        (false, UkGender::Feminine) => "загинула".into(),
        (false, UkGender::Neuter) => "загинуло".into(),
        (false, UkGender::Plural) => "загинули".into(),
        (false, UkGender::Masculine) => "загинув".into(),
    };
    let owner = owner.map_or_else(String::new, |o| format!(", {},", o.who));
    crate::capitalize_first(&format!("{name}{owner} {verb}"))
}

/// What a shopkeeper is: "власник крамниці".
struct Owner {
    who: &'static str,
    whom: &'static str,
    gender: UkGender,
}

/// "the newt"; "Izchak, the lighting store proprietor" with what he is.
fn victim(who: &str) -> (String, Option<Owner>) {
    let who = who.trim_end_matches(',');
    let Some((name, shop)) = who.split_once(", the ") else {
        return (beast(who), None);
    };
    let owner = match shop.ends_with("proprietrix") {
        true => Owner {
            who: "власниця крамниці",
            whom: "власницю крамниці",
            gender: UkGender::Feminine,
        },
        false => Owner {
            who: "власник крамниці",
            whom: "власника крамниці",
            gender: UkGender::Masculine,
        },
    };
    (beast(name), Some(owner))
}
