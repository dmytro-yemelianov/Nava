//! The keys of options, help and menus (M8b), and the commands of other files that are
//! tried before the keys of `action_of`.

use nethacked_core::{ActionAst, GoldUse};
use nethacked_data::WornMask;
use nethacked_i18n::Messages;
use nethacked_types::Direction;

use super::keys::Command;
use super::magic_keys::{self, magic_command, zap_direction};
use super::way_keys::kick_from_the_saddle;
use nethacked_sim::world::SimulationWorld;

/// A direction that is none, the saddle's kick, magic and M8b's menus, in that order.
pub(super) fn early_command(
    key: &str,
    answers: &[&str],
    world: &SimulationWorld,
) -> Option<Result<Command, String>> {
    if let Some(command) = strange_direction(key, answers, world) {
        return Some(Ok(command));
    }
    if let Some(command) = to_level(key, answers) {
        return Some(Ok(command));
    }
    let steed = kick_from_the_saddle(key, answers, world);
    match steed.or_else(|| magic_command(key, answers, world)) {
        Some(command) => Some(Ok(command)),
        None => menu_command(key, answers, world),
    }
}

/// `^V` to a row of the menu of levels.
// C: teleport.c level_tele
fn to_level(key: &str, answers: &[&str]) -> Option<Command> {
    match (key, answers) {
        ("^V", ["line ?", "pickrow  astral:"]) => Some(Command::ToAstral),
        ("^V", ["line ?", "pickrow Val-strt"]) => Some(Command::ToQuest),
        _ => None,
    }
}

/// A key after `m` whose window is the frontend's, or that does not take the prefix.
// C: cmd.c rhack, accept_menu_prefix
pub(super) fn after_m(prefix: &str, key: &str) -> Option<Command> {
    match (prefix, key) {
        ("m", "r") => Some(Command::Refused("read")),
        ("m", "i") => Some(Command::Refused("inventory")),
        // one weapon is a menu too; the goal's menu was left alone
        ("m", ")" | "_") => Some(Command::Inventory),
        _ => None,
    }
}

/// The armor `T` takes off: the letter's, or the one she wears, which C does not ask about.
// C: do_wear.c dotakeoff
fn taken_off(answers: &[&str], world: &SimulationWorld) -> Result<usize, String> {
    let letter = answers.first().and_then(|a| a.strip_prefix("yn "));
    let pack = world.invent();
    let at = pack.iter().position(|id| match letter {
        Some(l) => world.inv_letter(*id).to_string() == l,
        None => world.worn().owornmask(*id).intersects(WornMask::W_ARMOR),
    });
    at.ok_or("she wears no armor".into())
}

/// The command whose direction was answered with a key that is none. The driver's `\e` is
/// Escape, which C's `getdir` takes without a word.
// C: cmd.c getdir
fn strange_direction(key: &str, answers: &[&str], world: &SimulationWorld) -> Option<Command> {
    let at = match key {
        "^" | "f" | "c" => 0,
        "z" | "t" => 1,
        _ => return None,
    };
    let typed: Vec<&str> = (answers.get(at..)?.iter())
        .map_while(|a| a.strip_prefix("yn "))
        .collect();
    if typed.is_empty() || typed.iter().any(|key| zap_direction(key).is_some()) {
        return None;
    }
    let wand = (key == "z").then(|| magic_keys::index_of(answers.first(), world));
    Some(Command::NoDirection {
        keys: (typed.into_iter())
            .map(|key| if key == "\\e" { "\x1b" } else { key }.to_string())
            .collect(),
        trap: key == "^",
        then: wand.flatten().map(|at| ActionAst::ZapNowhere {
            item_index: at as u32,
        }),
    })
}

/// The commands of options, help and menus (M8b).
// C: cmd.c extcmdlist
fn menu_command(
    key: &str,
    answers: &[&str],
    world: &SimulationWorld,
) -> Option<Result<Command, String>> {
    let item_menu = |letter: &str| {
        let pack = world.invent();
        let at = pack
            .iter()
            .position(|id| world.inv_letter(*id).to_string() == letter);
        at.map(|i| Ok(Command::Act(ActionAst::ItemMenu(i))))
    };
    Some(Ok(Command::Act(match key {
        "f" => ActionAst::Fire(
            (answers.first())
                .and_then(|a| a.strip_prefix("yn "))
                .and_then(zap_direction)
                .unwrap_or(Direction::None),
        ),
        "T" => match taken_off(answers, world) {
            Ok(at) => ActionAst::TakeOff(at),
            Err(why) => return Some(Err(why)),
        },
        "\\s" if world.options.rest_on_space => ActionAst::Wait,
        "\\s" => {
            let line = Messages::unknown_command(" ", world.locale);
            return Some(Ok(Command::Unknown(line)));
        }
        "@" => ActionAst::TogglePickup,
        // her coins alone from its menu are a drop of gold
        "D" if answers != ["pick $"] => ActionAst::DropTypes,
        "$" if answers.first() == Some(&"pick $") => ActionAst::Gold(GoldUse::Menu),
        "$" => ActionAst::ShowGold,
        "`" => return Some(Ok(Command::ClassDiscoveries)),
        "^R" => return Some(Ok(Command::Inventory)), // C: display.c docrt
        "?" => ActionAst::Help,
        "&" => ActionAst::WhatDoes,
        "v" => ActionAst::Chronicle,
        "V" => ActionAst::VersionShort,
        "^A" => ActionAst::Repeat,
        "/" => ActionAst::WhatIs,
        // the letter of an object of the inventory's window opens its menu
        "i" => match answers {
            ["pick $", ..] => ActionAst::Gold(GoldUse::Menu),
            [pick, ..] => return item_menu(pick.strip_prefix("pick ")?),
            _ => return None,
        },
        _ => return None,
    })))
}
