//! What a scenario gave the hero's past before the log (`set` items of
//! `scripts/oracle/orcdeeds.h`, `@fruit`). No state line tells it, so it is
//! read from the script itself. The dead, the born and the genocided come
//! with the `vitals` lines.

use nethacked_types::ConductTracker;

use crate::fruit::Fruit;
use crate::world::SimulationWorld;

/// Applies the script's items before its `log on` to `world`.
pub(super) fn stage(world: &mut SimulationWorld, script: &str) {
    let lines = script.lines().map(str::trim);
    for line in lines.take_while(|l| *l != "log on") {
        // C: record.py gives it to the game as the option `fruit:`
        if let Some(name) = line.strip_prefix("@fruit ") {
            start_fruit(world, name);
        } else if let Some(item) = line.strip_prefix("set ") {
            item_of(world, item);
        }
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
        "achievement" => achievement(world, number as i8),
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
        "fruit" => new_fruit(world, &value.replace('_', " ")),
        // the state lines tell the rest
        _ => super::staged::item(world, key, value, words.next().and_then(|n| n.parse().ok())),
    }
}

/// A rank's sign is the gender it was gained in; a repeat is not recorded.
// C: insight.c record_achievement
// not modelled: record_achievement's chronicle line (M8, card A1)
fn achievement(world: &mut SimulationWorld, achidx: i8) {
    let had = &mut world.progress.history.uachieved;
    if !had
        .iter()
        .any(|a| a.unsigned_abs() == achidx.unsigned_abs())
    {
        had.push(achidx);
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
        "sokocheat" => &mut c.sokocheat,
        "pets" => &mut c.pets,
        _ => return None,
    })
}

// not modelled: fruitadd's singular and "candied" forms (M8, card R2)
/// The fruit of the game's start: the only one, of id 1.
// C: options.c fruitadd
fn start_fruit(world: &mut SimulationWorld, name: &str) {
    let fruits = &mut world.progress.history.fruits;
    fruits.pl_fruit = name.to_string();
    for fruit in fruits.list.iter_mut().filter(|f| f.fid == 1) {
        fruit.name = name.to_string();
    }
}

/// A fruit named during the game: it replaces the current one while none of
/// that was made, else it takes a new id.
// C: options.c fruitadd
fn new_fruit(world: &mut SimulationWorld, name: &str) {
    let fruits = &mut world.progress.history.fruits;
    fruits.pl_fruit = name.to_string();
    if let Some(had) = fruits.from_name(name) {
        fruits.current = had.fid;
        return;
    }
    if !fruits.made {
        let current = fruits.current;
        for fruit in fruits.list.iter_mut().filter(|f| f.fid == current) {
            fruit.name = name.to_string();
        }
        return;
    }
    let fid = fruits.list.iter().map(|f| f.fid).max().unwrap_or(0) + 1;
    let name = name.to_string();
    fruits.list.push(Fruit { fid, name });
    fruits.current = fid;
}
