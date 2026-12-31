//! What a scenario gave the hero's past before the log (`set` items of
//! `scripts/oracle/orcdeeds.h`, `@fruit`). No state line tells it, so it is
//! read from the script itself. The dead, the born and the genocided come
//! with the `vitals` lines.

use nethacked_arena::HowLost;
use nethacked_data::achievements::{ACH_BGRM, ACH_MINE, ACH_SOKO};
use nethacked_sim::replay_access::{MoveAccess, WorldAccess};
use nethacked_types::{BranchId, ConductTracker, Coord};

use super::loader::{scenario_file, script_of};
use super::{Trace, TraceEvent};
use nethacked_sim::world::SimulationWorld;

/// Applies the script's items before its `log on` to `world`.
pub(super) fn stage(world: &mut SimulationWorld, script: &str) {
    let lines = script.lines().map(str::trim);
    for line in lines.take_while(|l| *l != "log on") {
        // C: record.py gives it to the game as the option `fruit:`
        if let Some(name) = line.strip_prefix("@fruit ") {
            world.first_fruit(&unescaped(name));
        } else if let Some(wish) = line.strip_prefix("line ") {
            // `made` is on no state line: the wish for her fruit made one
            let fruits = &mut world.progress.history.fruits;
            let fid = fruits.from_name(wish, false).map(|f| f.fid);
            fruits.made |= fid == Some(fruits.current);
        } else if let Some(item) = line.strip_prefix("set ") {
            if !option_item(world, item) {
                item_of(world, item);
            }
        }
    }
}

/// `set option TEXT` and `set exception TEXT`: true if `item` is one of them.
// C: options.c parseoptions, add_autopickup_exception
pub(super) fn option_item(world: &mut SimulationWorld, item: &str) -> bool {
    if let Some(text) = item.strip_prefix("option ") {
        world.set_option(text);
    } else if let Some(text) = item.strip_prefix("exception ") {
        world.add_exception(text);
    } else {
        return false;
    }
    true
}

/// `set lost X Y KIND`: how the objects on that square left her pack.
// C: scripts/oracle/oraclestate.h, of obj.h how_lost
pub(super) fn lose(world: &mut SimulationWorld, item: &str) {
    let mut words = item.strip_prefix("lost ").unwrap_or_default().split(' ');
    let x = words.next().and_then(|n| n.parse().ok());
    let y = words.next().and_then(|n| n.parse().ok());
    let Some(at) = x.zip(y).and_then(|(x, y)| Coord::new(x, y)) else {
        return;
    };
    let how = match words.next() {
        Some("thrown") => HowLost::Thrown,
        Some("dropped") => HowLost::Dropped,
        Some("stolen") => HowLost::Stolen,
        Some("exploding") => HowLost::Exploding,
        _ => return,
    };
    for id in world.arena.items_at_floor(at) {
        world.arena.items[id].obj.how_lost = how;
    }
}

/// The `set lost` items before the log, once the floor's objects are in the world.
pub(super) fn lost(world: &mut SimulationWorld, t: &Trace) {
    let script = script_of(t.header.get("scenario").map_or("", String::as_str));
    let lines = script.lines().map(str::trim).take_while(|l| *l != "log on");
    for item in lines.filter_map(|l| l.strip_prefix("set ")) {
        if item.starts_with("lost ") {
            lose(world, item);
        }
    }
}

/// `dnum` and `dlevel` of a level outside the main dungeon, where the loader
/// puts the hero.
fn level_begun(event: &TraceEvent) -> Option<(BranchId, usize)> {
    let TraceEvent::State { tag, text } = event else {
        return None;
    };
    let begun = text.strip_prefix("begin ").filter(|_| tag == "level")?;
    let field = |key| begun.split(' ').find_map(|f| f.strip_prefix(key));
    let (dnum, dlevel) = (field("dnum=")?, field("dlevel=")?);
    let branch = *BranchId::ALL.get(dnum.parse::<usize>().ok()?)?;
    let outside = branch != BranchId::DungeonsOfDoom;
    outside.then_some((branch, dlevel.parse().ok()?))
}

/// A level teleport before the log brought the hero to her level: the news of
/// that arrival is in her past.
// C: part of do.c goto_level
pub(super) fn arrive(world: &mut SimulationWorld, t: &Trace) {
    let script = script_of(t.header.get("scenario").map_or("", String::as_str));
    let mut before = script.lines().map(str::trim).take_while(|l| *l != "log on");
    if !before.any(|l| l == "key ^V") {
        return;
    }
    if let Some((dnum, dlevel)) = t.events.iter().find_map(level_begun) {
        (world.current_branch, world.depth) = (dnum, dlevel);
    }
    world.level_reached();
    // the lines before the log have told of what she achieved, not her chronicle
    let told = std::mem::take(&mut world.progress.history.uachieved);
    let uz = world.u_uz();
    if world.In_mines(uz) {
        world.record_achievement(ACH_MINE as i8);
    } else if uz.dnum == world.dungeon.topology.sokoban_dnum {
        world.record_achievement(ACH_SOKO as i8);
    } else if world.at_level(world.dungeon.topology.bigroom_level) {
        world.record_achievement(ACH_BGRM as i8);
    }
    world.livelog_new_level();
    world.reach_mine_town();
    if !told.is_empty() {
        world.progress.history.uachieved = told;
    }
}

fn item_of(world: &mut SimulationWorld, item: &str) {
    let mut words = item.split_whitespace();
    let (Some(key), Some(value)) = (words.next(), words.next()) else {
        return;
    };
    let number = value.parse::<i64>().unwrap_or(0);
    let history = &mut world.progress.history;
    match key {
        "achievement" => world.record_achievement(number as i8),
        "minor_oracle" => history.minor_oracle = number != 0,
        "major_oracle" => history.major_oracle = number != 0,
        "read_tribute" => history.read_tribute = number != 0,
        // C: rumors.c oracle_keep_oracles of the kit: the first N
        "oracle_cnt" => {
            history.oracles.load();
            history.oracles.loc.truncate(number as usize);
        }
        "conduct" => {
            let n = words.next().and_then(|n| n.parse().ok()).unwrap_or(0);
            conduct(world, value, n);
        }
        "fruit" => drop(world.set_option(&format!("fruit:{}", value.replace('_', " ")))),
        // the state lines tell the rest
        _ => super::staged::item(world, key, value, words.next().and_then(|n| n.parse().ok())),
    }
}

fn conduct(world: &mut SimulationWorld, field: &str, n: u32) {
    let roleplay = &mut world.progress.history.roleplay;
    let flag = n != 0;
    match field {
        "blind" => roleplay.blind = flag,
        "nudist" => roleplay.nudist = flag,
        "deaf" => roleplay.deaf = flag,
        "pauper" => roleplay.pauper = flag,
        "reroll" => roleplay.reroll = flag,
        "numbones" => roleplay.numbones = n,
        "numrerolls" => roleplay.numrerolls = n,
        _ => {
            if let Some(count) = counted(&mut world.conducts, field) {
                *count = n;
            }
        }
    }
}

fn counted<'a>(c: &'a mut ConductTracker, field: &str) -> Option<&'a mut u32> {
    Some(match field {
        "unvegetarian" => &mut c.unvegetarian,
        "unvegan" => &mut c.unvegan,
        "food" => &mut c.food,
        "gnostic" => &mut c.gnostic,
        "weaphit" => &mut c.weaphit,
        "killer" => &mut c.killer,
        "literate" => &mut c.literate,
        "polypiles" => &mut c.polypiles,
        "polyselfs" => &mut c.polyselfs,
        "wishes" => &mut c.wishes,
        "wisharti" => &mut c.wisharti,
        "failed_wishes" => &mut c.failed_wishes,
        "sokocheat" => &mut c.sokocheat,
        "pets" => &mut c.pets,
        _ => return None,
    })
}

/// The text of a script's `@fruit`, whose `\xNN` record.py turns into its byte.
fn unescaped(text: &str) -> String {
    let mut parts = text.split("\\x");
    let mut out = parts.next().unwrap_or_default().to_string();
    for part in parts {
        let code = part
            .get(..2)
            .and_then(|hex| u8::from_str_radix(hex, 16).ok());
        out.extend(code.map(char::from));
        out += part.get(2..).unwrap_or_default();
    }
    out
}

/// The scene's own `noflip`, which stays in C's `gc.coder`: the next level file, of the level
/// that `^V` goes to, takes it over.
// C: sp_lev.c lspo_level_flags, create_des_coder
pub(super) fn flips(w: &mut SimulationWorld, t: &Trace) {
    let scenario = t.header.get("scenario").map_or("", String::as_str);
    let script = script_of(scenario);
    let mut logged = script.lines().map(str::trim).skip_while(|l| *l != "log on");
    if !logged.any(|l| l == "key ^V") {
        return;
    }
    let own = scenario_file(scenario, "lua");
    let included = { own.lines() }
        .filter_map(|l| l.trim().strip_prefix("--@include "))
        .map(|name| scenario_file(&format!("lib/{}", name.trim()), "lua"));
    let files: Vec<String> = included.chain([own.clone()]).collect();
    if files.iter().any(|f| f.contains("\"noflip\"")) {
        w.coder_mut().allow_flips = 0;
    }
}
