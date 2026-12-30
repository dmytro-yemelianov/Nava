//! The first of a kind, the genocides, the finds, the thefts and the meals.

use super::words::{beast, cased, kinds, person, thing};
use super::Hero;
use crate::imagined::{Case, UkGender};
use crate::{declension, Messages};
use nethacked_types::Locale;

/// The first of a kind, the genocides, the finds and the thefts.
pub(super) fn other(text: &str, hero: Hero) -> Option<String> {
    let rest = |prefix: &str| text.strip_prefix(prefix);
    if let Some(title) = rest("attained the rank of ") {
        let (title, level) = title.strip_suffix(')')?.split_once(" (level ")?;
        let title = Messages::rank_title_by(title, hero.female, Locale::Uk);
        let got = hero.past("здобув");
        return Some(format!("{got} звання «{title}» (рівень {level})"));
    }
    if let Some(prize) = rest("acquired the Mines' End ") {
        let got = hero.past("здобув");
        return Some(format!("{got} скарб дна Копалень: {}", thing(prize)));
    }
    if let Some(prize) = rest("acquired the Sokoban ") {
        let got = hero.past("здобув");
        return Some(format!("{got} нагороду Сокобана: {}", thing(prize)));
    }
    if let Some(n) = text.strip_suffix(" Sokoban level") {
        let n = n
            .strip_prefix("completed ")?
            .trim_end_matches(char::is_alphabetic);
        let done = hero.v("пройшов", "пройшла");
        return Some(format!("{done} {n}-й рівень Сокобана"));
    }
    if let Some(bag) = rest("just blew up ") {
        let how = match bag.ends_with(" via tipping") {
            true => " під час висипання",
            false => "",
        };
        let did = hero.past("підірвав");
        return Some(format!("щойно {did} бездонну торбу{how}"));
    }
    if let Some((_, first)) = rest("performed ").and_then(|r| r.split_once(" first genocide ")) {
        let kind = first.strip_prefix('(')?.strip_suffix(')')?;
        let did = hero.past("винищив");
        return Some(format!("уперше {did} {}", kinds(kind)));
    }
    if let Some(gone) = rest("genocided ") {
        return Some(format!("{} {}", hero.past("винищив"), kinds(gone)));
    }
    if let Some((who, _)) = text.split_once(" has granted access to proceed deeper into the ") {
        let (who, female) = person(who)?;
        let allowed = if female {
            "дозволила"
        } else {
            "дозволив"
        };
        return Some(format!("{who} {allowed} пройти далі в завданні"));
    }
    if let Some(who) = text.strip_suffix(" has expelled you from the quest") {
        let (who, female) = person(who)?;
        let expelled = if female {
            "вигнала"
        } else {
            "вигнав"
        };
        return Some(format!("{who} {expelled} вас із завдання"));
    }
    holdings(text, hero)
}

/// What she came by, spent, spoiled or ate for the first time.
fn holdings(text: &str, hero: Hero) -> Option<String> {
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
        let what = cased(&thing(what), Case::Accusative);
        return Some(format!("{} {what}{place}", hero.v("знайшов", "знайшла")));
    }
    if let Some((what, own)) = rest("chose ").and_then(|r| r.split_once(" to be named ")) {
        let what = cased(&thing(what), Case::Dative);
        return Some(format!("{} {what} ім'я {own}", hero.past("дав")));
    }
    if let Some((_, sword)) = rest("had ").and_then(|r| r.split_once(" wielded ")) {
        let sword = sword.strip_suffix(" transformed into Excalibur")?;
        let sword = thing(sword);
        let became = match declension::gender_of(&sword) {
            Some(UkGender::Feminine) => "стала",
            Some(UkGender::Neuter) => "стало",
            _ => "став",
        };
        return Some(format!("{sword} в руках {became} Екскалібуром"));
    }
    if let Some(weapon) = rest("hit with a wielded weapon (") {
        let weapon = weapon.strip_suffix(") for the first time")?;
        let (hit, held) = (hero.past("вдарив"), hero.past("тримав"));
        return Some(format!(
            "уперше {hit} зброєю, яку {held} в руках ({})",
            thing(weapon)
        ));
    }
    if let Some((demon, sum)) = rest("bribed ").and_then(|r| r.split_once(" with ")) {
        let n: i64 = sum.split(' ').next()?.parse().ok()?;
        let coins = crate::counts::uk_n(n, "зоркмід", "зоркміди", "зоркмідів");
        let gave = hero.past("дав");
        return Some(format!(
            "{gave} хабар за безпечний прохід ({}): {coins}",
            beast(demon)
        ));
    }
    if let Some((sum, from)) =
        rest("stole ").and_then(|r| r.split_once(" worth of merchandise from "))
    {
        let n: i64 = sum.split(' ').next()?.parse().ok()?;
        let coins = crate::counts::uk_n(n, "зоркмід", "зоркміди", "зоркмідів");
        let shk = from.split_once("' ").or_else(|| from.split_once("'s "))?.0;
        let did = hero.v("украв", "украла");
        return Some(format!("{did} товару на {coins} (крамар {shk})"));
    }
    conduct(text, hero).or_else(|| meals(text, hero))
}

fn meals(text: &str, hero: Hero) -> Option<String> {
    let rest = |prefix: &str| text.strip_prefix(prefix);
    if let Some(pet) = rest("obtained ").and_then(|r| r.split_once(" first pet (")) {
        let got = hero.v("завів", "завела");
        let pet = cased(&beast(pet.1.strip_suffix(')')?), Case::Accusative);
        return Some(format!("{got} першого улюбленця: {pet}"));
    }
    if text.starts_with("polymorphed ") && text.contains(" first ") {
        return Some(format!("уперше {} річ", hero.past("перетворив")));
    }
    if let Some(food) = rest("ate for the first time - ") {
        return Some(format!(
            "уперше {} {}",
            hero.v("з'їв", "з'їла"),
            crate::acc(thing(food))
        ));
    }
    if let Some(food) = rest("ate for the first time (") {
        let food = thing(food.strip_suffix(')')?);
        return Some(format!(
            "уперше {} {}",
            hero.v("з'їв", "з'їла"),
            crate::acc(&food)
        ));
    }
    let conducts = [
        (
            "consumed animal products",
            ("спожив", "спожила"),
            "продукт тваринного походження",
        ),
        (
            "tasted meat by-products",
            ("скуштував", "скуштувала"),
            "м'ясні субпродукти",
        ),
        ("tasted meat", ("скуштував", "скуштувала"), "м'ясо"),
    ];
    let ((male, female), what, how) = conducts
        .iter()
        .find_map(|(en, verb, what)| Some((*verb, *what, rest(en)?)))?;
    let food = match how.strip_prefix(" for the first time, by eating ") {
        Some(food) => food,
        None => how
            .strip_suffix(") for the first time")?
            .strip_prefix(" (")?,
    };
    let did = hero.v(male, female);
    Some(format!("уперше {did} {what} — {}", thing(food)))
}

/// The conducts she broke by chewing and by dropping.
fn conduct(text: &str, hero: Hero) -> Option<String> {
    let rest = |prefix: &str| text.strip_prefix(prefix);
    if let Some(through) = rest("ate for the first time, by chewing through ") {
        let ate = hero.v("поїв", "поїла");
        let through = super::words::chewed(through);
        return Some(format!("уперше {ate}, прогризши {through}"));
    }
    if let Some((what, _)) =
        rest("eschewed atheism, by dropping ").and_then(|r| r.split_once(" on an altar"))
    {
        let gave = hero.v("відмовився", "відмовилася");
        let what = cased(&thing(what), Case::Accusative);
        return Some(format!("{gave} від атеїзму, поклавши на вівтар {what}"));
    }
    None
}
