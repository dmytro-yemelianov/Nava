//! What C writes once at the start of a log of the hero's past: `seen` (a level of
//! `svm.mapseenchn`, when she left one), `achieved` (`u.uachieved`) and `known` (the names).

use nethacked_arena::DLevel;
use nethacked_data::ObjIdx;
use serde_json::Value;

use super::loader::int;
use super::state::StateLine;
use nethacked_sim::dungeon::{Cemetery, MapSeen, MapSeenFeat, MapSeenFlags, MapSeenRoom};
use nethacked_sim::world::SimulationWorld;

/// `achieved list=[..]`: her achievements in C's order.
// C: scripts/oracle/orcdeeds.h orc_past
pub(super) fn achieved(world: &mut SimulationWorld, line: &StateLine) {
    let list = numbers(line.fields.get("list"));
    world.progress.history.uachieved = list.into_iter().map(|n| n as i8).collect();
}

/// `known list=[..]`: the object types whose names she knows (`@names`), the others not.
// C: scripts/oracle/orcdeeds.h orc_known_names; objclass.h oc_name_known
pub(super) fn known(world: &mut SimulationWorld, line: &StateLine) {
    let list = numbers(line.fields.get("list"));
    for idx in ObjIdx::all() {
        let otyp = i64::from(idx.0 + ObjIdx::C_FIRST);
        world.set_oc_name_known_at(idx, list.contains(&otyp));
    }
}

/// `seen dnum= dlevel= ..`: the next level of C's chain; the first one drops
/// what the loader's world had.
// C: scripts/oracle/orcdeeds.h orc_past_level; dungeon.h struct mapseen
pub(super) fn seen(world: &mut SimulationWorld, line: &StateLine, first: bool) {
    let f = &line.fields;
    let lev = DLevel {
        dnum: int(f, "dnum") as i16,
        dlevel: int(f, "dlevel") as i16,
    };
    if let Some(def) = world.dungeon.dungeons.get_mut(lev.dnum as usize) {
        def.dunlev_ureached = int(f, "ureached") as i16;
    }
    let mut m = MapSeen::new(lev);
    m.br = Some(int(f, "br") as i32).filter(|&br| br >= 0);
    m.feat = feat(&numbers(f.get("feat")));
    m.flags = flags(int(f, "flags"));
    m.custom = f.get("custom").and_then(Value::as_str).map(String::from);
    rooms(&mut m.msrooms, f.get("rooms"));
    m.final_resting_place = dead(f.get("dead"));
    if first {
        world.dungeon.mapseen.clear();
    }
    world.dungeon.mapseen.push(m);
}

fn numbers(v: Option<&Value>) -> Vec<i64> {
    let list = v.and_then(Value::as_array).into_iter().flatten();
    list.filter_map(Value::as_i64).collect()
}

fn feat(n: &[i64]) -> MapSeenFeat {
    let at = |i: usize| n.get(i).copied().unwrap_or_default() as u8;
    MapSeenFeat {
        nfount: at(0),
        nsink: at(1),
        naltar: at(2),
        nthrone: at(3),
        ngrave: at(4),
        ntree: at(5),
        water: at(6),
        lava: at(7),
        ice: at(8),
        nshop: at(9),
        ntemple: at(10),
        msalign: at(11),
        shoptype: at(12),
    }
}

fn flags(bits: i64) -> MapSeenFlags {
    let bit = |i: u8| bits >> i & 1 != 0;
    MapSeenFlags {
        notreachable: bit(0),
        forgot: bit(1),
        knownbones: bit(2),
        oracle: bit(3),
        sokosolved: bit(4),
        bigroom: bit(5),
        castle: bit(6),
        castletune: bit(7),
        valley: bit(8),
        msanctum: bit(9),
        ludios: bit(10),
        roguelevel: bit(11),
        quest_summons: bit(12),
        questing: bit(13),
        vibrating_square: bit(14),
    }
}

/// `rooms=[[i,seen,untended],..]`: the rooms she knows something of.
fn rooms(msrooms: &mut [MapSeenRoom], v: Option<&Value>) {
    for row in v.and_then(Value::as_array).into_iter().flatten() {
        let n = numbers(Some(row));
        let [i, seen, untended] = n[..] else { continue };
        if let Some(room) = msrooms.get_mut(i as usize) {
            *room = MapSeenRoom {
                seen: seen != 0,
                untended: untended != 0,
            };
        }
    }
}

/// `dead=[["who","how",known],..]`: C's `final_resting_place`, as far as the
/// overview reads it.
fn dead(v: Option<&Value>) -> Vec<Cemetery> {
    let rows = v.and_then(Value::as_array).into_iter().flatten();
    let row = |r: &Value| {
        let text = |i: usize| r.get(i).and_then(Value::as_str).map(String::from);
        Some(Cemetery {
            who: text(0)?,
            how: text(1)?,
            bonesknown: r.get(2).and_then(Value::as_i64) == Some(1),
            ..Cemetery::default()
        })
    };
    rows.filter_map(row).collect()
}
