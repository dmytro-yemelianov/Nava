//! What a scenario gave the hero's past before the log (`set` items of
//! `scripts/oracle/orcdeeds.h`, `@fruit`). No state line tells it, so it is
//! read from the script itself. The dead, the born and the genocided come
//! with the `vitals` lines.

use nethacked_types::ConductTracker;

use crate::world::SimulationWorld;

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
        "fruit" => world.change_fruit(&value.replace('_', " ")),
        _ => {} // the state lines tell the rest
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
