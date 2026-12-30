//! The keys of the lists of the pack and of what she knows (M8b I1), and the debug
//! mode's `#wizkill`, which fills the list of the vanquished.

use nethacked_arena::ItemId;
use nethacked_core::ActionAst;
use nethacked_i18n::monnam::Article;
use nethacked_i18n::{Locale, Messages};
use nethacked_sim::replay_access::WorldAccess;
use nethacked_types::Coord;

use super::keys::{direction, Command};
use super::magic_keys::zap_direction;
use nethacked_sim::events::GameEvent;
use nethacked_sim::mdeath::XKILL_NOMSG;
use nethacked_sim::replay_access::say;
use nethacked_sim::world::SimulationWorld;

/// The rows of `docallcmd`'s menu with the option `lootabc`, by their letters.
// C: do_name.c docallcmd
const NAME_ROWS: &str = "miofda";

/// `\`, `#adjust` and `f` of an empty quiver; `None` for the other keys.
// C: cmd.c extcmdlist
pub(super) fn list_command(
    key: &str,
    answers: &[&str],
    world: &SimulationWorld,
) -> Option<Command> {
    match (key, answers) {
        ("\\", _) => Some(Command::Discoveries),
        ("#", ["ext adjust", from, to]) => Some(Command::Act(ActionAst::Adjust {
            from: one_letter(from)?,
            to: one_letter(to)?,
            count: None,
        })),
        ("#", ["ext name", pick]) if world.options.lootabc => {
            let row = usize::from(*pick.strip_prefix("pick ")?.as_bytes().first()? - b'a');
            (NAME_ROWS.as_bytes().get(row) == Some(&b'm')).then_some(Command::NameMonster)
        }
        ("C", ["pick m", ..]) => Some(Command::NameMonster),
        ("f", ["yn \\e"]) if world.uquiver().is_none() => {
            let filled = world.options.autoquiver && world.autoquiver_pick().is_some();
            (!filled).then_some(Command::FireNothing)
        }
        // C: dothrow.c dofire, which asks what to fire, then where to
        ("f", [item, dir]) if world.uquiver().is_none() && !world.options.autoquiver => {
            let letter = one_letter(item)?;
            let item = world
                .invent()
                .into_iter()
                .find(|id| world.inv_letter(*id) == letter)?;
            Some(Command::Act(ActionAst::FireRefill {
                item,
                count: 0,
                shotlimit: None,
                dir: zap_direction(dir.strip_prefix("yn ")?),
            }))
        }
        _ => None,
    }
}

fn one_letter(answer: &str) -> Option<char> {
    let mut chars = answer.strip_prefix("yn ")?.chars();
    chars.next().filter(|_| chars.next().is_none())
}

/// Whether the group is a `#wizkill` that still asks for its next monster.
pub(super) fn slaying(group: &[String]) -> bool {
    let killing = group.iter().any(|g| g == "ext wizkill");
    // her own square asks whether she wants to die
    let herself = group.iter().any(|g| g == "line yes");
    killing && !herself && group.last().is_none_or(|g| g != "key \\e")
}

/// The squares where the cursor of `#wizkill` picked its monsters; `None` when it
/// picked her own, which asks whether she wants to die.
// C: wizcmds.c wiz_kill
pub(super) fn slain(group: &[String], world: &SimulationWorld) -> Option<Vec<Coord>> {
    let from = group.iter().position(|g| g == "ext wizkill")?;
    if group.iter().any(|g| g == "line yes") {
        return None;
    }
    let u = world.hero_coord();
    let (mut x, mut y) = (u.x as i64, u.y as i64);
    let mut squares = Vec::new();
    for key in group[from..].iter().filter_map(|g| g.strip_prefix("key ")) {
        match direction(key) {
            Some((_, (dx, dy))) => (x, y) = (x + dx, y + dy),
            None if key == "." && (x, y) == (u.x as i64, u.y as i64) => return None,
            None if key == "." => squares.push(Coord::new_unchecked(x as usize, y as usize)),
            None => {}
        }
    }
    Some(squares)
}

/// `#wizkill`: the monsters at `squares` die by her hand, and no time passes.
// C: wizcmds.c wiz_kill
pub(super) fn slay(world: &mut SimulationWorld, squares: &[Coord], events: &mut Vec<GameEvent>) {
    for &at in squares {
        let Some(mon) = world.m_at(at) else {
            return;
        };
        let who = world.monster_view(mon);
        let loc = world.locale;
        let name = nethacked_i18n::monnam::x_monnam(&who, Article::The, None, 0, false, loc);
        let destroy = world
            .mdat(mon)
            .is_some_and(nethacked_data::mondata::nonliving);
        say(events, &Messages::you_kill(destroy, &name, loc));
        world.xkilled(mon, XKILL_NOMSG, events);
    }
    world.dmonsfree();
}

/// The rows of a menu of `query_objlist` without `USE_INVLET` that lists `ids`, by
/// class with the option `sortpack`.
// C: pickup.c query_objlist
pub(super) fn listed_order(world: &SimulationWorld, ids: &[ItemId]) -> Vec<ItemId> {
    let mut listed = world.loot_order(ids, world.menu_sort(false));
    if world.options.sortpack {
        world.group_by_class(&mut listed);
    }
    listed
}

/// `` ` ``: the class picked last, in the order picked before it, if C asked for one.
// C: o_init.c doclassdisco, choose_disco_sort
pub(super) fn class_discoveries(
    world: &mut SimulationWorld,
    replies: &[String],
) -> Option<GameEvent> {
    let mut picks = replies.iter().filter_map(|r| r.strip_prefix("pickrow "));
    let mut class = picks.next()?;
    if let Some(next) = picks.next() {
        let orders = Messages::disco_orders(world.locale);
        let order = orders.iter().find(|(_, descr)| descr.contains(class))?.0;
        world.step_player_action(ActionAst::SortDiscoveries(order));
        class = next;
    }
    let classes = world.discovered_classes();
    let named =
        |c: &&nethacked_sim::DiscoClass| Messages::disco_class(**c, world.locale).contains(class);
    let class = *classes.iter().find(named)?;
    let lines = world.doclassdisco(class);
    Some(page_of(&lines, world.locale))
}

/// `\`: the list as C's window has it.
// C: o_init.c dodiscovered
pub(super) fn discoveries(world: &mut SimulationWorld) -> GameEvent {
    let lines = world.dodiscovered();
    page_of(&lines, world.locale)
}

fn page_of(lines: &[nethacked_sim::DiscoLine], locale: Locale) -> GameEvent {
    let text = |line: &nethacked_sim::DiscoLine| line.text().trim_end().to_string();
    match lines.is_empty() {
        true => GameEvent::LogMessage {
            text: Messages::havent_discovered_anything(locale).into(),
        },
        false => GameEvent::Page {
            title: String::new(),
            lines: lines.iter().map(text).collect(),
        },
    }
}
