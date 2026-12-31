//! The keys of the ways she goes, and of the kick, as the engine's action.

use nethacked_core::{ActionAst, RunMode};
use nethacked_data::commands::EXT_COMMANDS;
use nethacked_types::Coord;

use super::keys::{direction, Command};
use nethacked_sim::{options::pad_key, world::SimulationWorld};

/// A step, a fight or a run, as the prefix and the case of the key tell.
pub(super) fn walk(prefix: &str, key: &str, hero: Coord) -> Option<ActionAst> {
    if let Some((dir, (dx, dy))) = direction(key) {
        let at = Coord::new_unchecked((hero.x as i64 + dx) as usize, (hero.y as i64 + dy) as usize);
        return Some(match prefix {
            "F" => ActionAst::MeleeAttack(at),
            "G" => ActionAst::Run(dir, RunMode::Run),
            "g" => ActionAst::Run(dir, RunMode::Rush),
            _ => ActionAst::Move(dir),
        });
    }
    // C `do_run_<dir>`: the shifted way
    let (dir, _) = direction(&key.to_lowercase())?;
    Some(ActionAst::Run(dir, RunMode::Shift))
}

/// "Kick your steed?": a rider who says no takes no time.
// C: dokick.c dokick
pub(super) fn kick_from_the_saddle(
    key: &str,
    answers: &[&str],
    world: &SimulationWorld,
) -> Option<Command> {
    let kick = Command::Act(ActionAst::Kick(world.hero_coord()));
    let asked = key == "^D" && world.hero.mount.is_some();
    asked.then(|| {
        if answers == ["yn y"] {
            kick
        } else {
            Command::Inventory
        }
    })
}

/// C's `m` prefix forces a search or a rest (`iflags.menu_requested`); twice, it is none.
pub(super) fn after_prefixes(group: &[String], action: Command, travels: bool) -> (Command, bool) {
    let prefixes = group.iter().filter(|g| *g == "key m").count();
    let action = match prefixes {
        2.. => Command::AfterTwoPrefixes(Box::new(action)),
        _ => action,
    };
    (action, !travels && prefixes > 0)
}

/// A key that is a command, as the keys of a trace without `number_pad` give it: with the
/// number pad `j` jumps.
// C: cmd.c reset_commands
pub(super) fn under_pad(w: &SimulationWorld, group: &[String], line: &str) -> Vec<String> {
    let pad = w.options.screen.number_pad;
    let key = line.strip_prefix("key ").filter(|k| k.len() == 1);
    let typed = key.and_then(|k| k.chars().next());
    let Some(typed) = typed.filter(|_| pad != 0 && group.is_empty()) else {
        return vec![line.to_owned()];
    };
    let key = pad_key(pad, typed);
    let by_key = |k: char| {
        EXT_COMMANDS
            .iter()
            .find(|c| c.key.map(char::from) == Some(k))
    };
    match key {
        Some(k) if k.is_ascii() => vec![format!("key {k}")],
        Some(k) => match by_key(k) {
            Some(c) => vec!["key #".into(), format!("ext {}", c.name)],
            None => vec![line.to_owned()],
        },
        None => vec![line.to_owned()],
    }
}

#[cfg(test)]
mod tests {
    use super::under_pad;
    use nethacked_sim::world::SimulationWorld;

    #[test]
    fn a_key_under_number_pad_is_read_as_its_command() {
        let mut w = SimulationWorld::new_with_seed(1);
        let read = |w: &_, line| under_pad(w, &[], line);
        assert_eq!(read(&w, "key 4"), ["key 4"]);
        w.options.screen.number_pad = 1;
        assert_eq!(read(&w, "key 4"), ["key h"]);
        assert_eq!(read(&w, "key l"), ["key #", "ext loot"]);
        assert_eq!(read(&w, "yn 4"), ["yn 4"]);
        let begun = ["key #".to_owned()];
        assert_eq!(under_pad(&w, &begun, "key 4"), ["key 4"]);
    }
}
