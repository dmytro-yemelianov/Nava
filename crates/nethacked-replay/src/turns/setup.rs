//! The world of [`super::replay_turns`] before the first command and after a command of
//! the driver.

use nethacked_data::{mondata, props::Prop, MonsterSpeciesId};
use nethacked_sim::replay_access::{JumpAccess, MoveAccess, WorldAccess};

use std::panic::{catch_unwind, AssertUnwindSafe};

use nethacked_core::NORMAL_SPEED;
use nethacked_types::{BranchId, Coord, Tile, TrapType};

use super::super::deeds;
use super::Draw;
use nethacked_sim::mon_types::MmFlags;
use nethacked_sim::mvitals::G_EXTINCT;
use nethacked_sim::object_timers::{ObjectTimerKind, ObjectTimerTarget};
use nethacked_sim::replay_access::accessible_at;
use nethacked_sim::world::SimulationWorld;

/// The world where C's hero has looked round (its `vision_recalc` before the
/// first command): what she sees then stays until the next one.
pub(super) fn looked(world: &SimulationWorld) -> SimulationWorld {
    let mut w = world.clone();
    w.vision = w.view_from_here();
    w
}

/// No line of a trace names the squares' `seenv` or what the map shows of them: the map as she
/// sees it from her square, for a command that reads it.
// C: vision.c vision_recalc
pub(super) fn drawn(w: &mut SimulationWorld) {
    w.vision_recalc();
    w.update_memory();
}

/// The ground of the squares she has seen (`seenv`) and does not see now, as it is.
// C: rm.h struct rm seenv
pub(super) fn remember_seen(w: &mut SimulationWorld, seen: &[(Coord, u8)]) {
    for &(at, seenv) in seen {
        if w.remembered_glyph(at).is_none() {
            w.level.set_seenv(at, seenv);
            let mut saw = w.sight_of(at, None, None);
            // a script made the engraving there after she saw the square
            saw.ground.iter_mut().for_each(|g| g.engraving = false);
            w.level.last_seen.insert(at, saw);
            let glyph = w.terrain_glyph(at);
            w.level.remember(at, glyph, None);
        }
    }
}

/// What no line of a trace names: the harness answered the Amulet's wish while it set the
/// scene, and `polymon` has told a hero in another form of her load (`go.oldcap`).
// C: polyself.c polymon, its encumber_msg; allmain.c moveloop_core, amulet_wish
pub(super) fn as_she_was_told(w: &mut SimulationWorld) {
    w.progress.history.amulet_wish = w.hero_has_amulet();
    if w.hero.upolyd() {
        w.progress.last_reported_encumbrance = w.hero_encumbrance();
    }
}

/// The commands of the driver, not of the hero: the world takes the lines.
pub(super) fn is_setup(cmd: &str) -> bool {
    // ^F is the debug mode's map of the level
    [
        "mkmon ",
        "monset ",
        "set ",
        "maketrap ",
        "hungry ",
        "alone",
        "beside portal",
        "jump ",
        "key ^F",
        "mklv ",
    ]
    .iter()
    .any(|p| cmd.starts_with(p))
}

/// The world after a command of the driver. After `alone` only the angels stay: C tells the
/// monsters it took away only after the next command (scripts/oracle/oraclestate.h), and the
/// same for the egg's time that `set hatch` gives.
pub(super) fn set_up(exp: &SimulationWorld, group: &[String], draws: Vec<Draw>) -> SimulationWorld {
    let mut w = looked(exp);
    let mut draws = Some(draws);
    if group.iter().any(|g| g == "alone") {
        w.attach_soft_tape(draws.take().unwrap_or_default());
        let angel = w.species_index(MonsterSpeciesId::ANGEL);
        for mon in w.fmon() {
            if w.monsndx(mon) != angel {
                w.mongone(mon, &mut Vec::new());
            }
        }
        w.dmonsfree();
    }
    for line in group.iter().filter_map(|g| g.strip_prefix("mkmon ")) {
        mkmon(&mut w, line, &mut draws);
    }
    for line in group.iter().filter_map(|g| g.strip_prefix("mklv ")) {
        mklv(&mut w, line, &mut draws);
    }
    let mut there = group.iter().filter_map(|g| staged_at(&w, g));
    if let Some(at) = there.next_back() {
        stand_at(&mut w, at);
    }
    for line in group.iter().filter_map(|g| g.strip_prefix("set hatch ")) {
        set_hatch(&mut w, line);
    }
    for line in group.iter().filter_map(|g| g.strip_prefix("set ")) {
        set_state(&mut w, line);
    }
    w
}

/// The lines of the driver, with every `set` since the last command, which
/// `sets` keeps: the world is made anew for each group.
pub(super) fn with_all_sets(sets: &mut Vec<String>, group: Vec<String>) -> Vec<String> {
    let (new, mut group): (Vec<_>, Vec<_>) = group.into_iter().partition(|g| g.starts_with("set "));
    sets.extend(new);
    group.extend(sets.iter().cloned());
    group
}

/// Whether the group is `jump X Y`.
pub(super) fn is_jump(group: &[String]) -> bool {
    group.iter().all(|g| g.starts_with("jump "))
}

/// `jump X Y` in the world that goes on: C tells of it only after the next command.
pub(super) fn jump(w: &mut SimulationWorld, group: &[String]) {
    for at in group
        .iter()
        .filter_map(|g| staged_at(w, g))
        .collect::<Vec<_>>()
    {
        stand_at(w, at);
    }
}

/// The driver puts her there: a monster in her way goes, a wall becomes a floor and loses
/// the bits of `wall_info`.
// C: scripts/oracle/oraclestate.h oracle_stage
fn stand_at(w: &mut SimulationWorld, at: Coord) {
    if let Some(mon) = w.m_at(at) {
        w.mongone(mon, &mut Vec::new());
    }
    if !accessible_at(w.level.get_tile(at)) {
        w.level.set_tile(at, Tile::Room);
        let sq = w.level.sq.entry(at).or_default();
        (sq.nondiggable, sq.nonpasswall) = (false, false);
    }
    w.teleds_with_no_flags(at, &mut Vec::new());
}

/// `beside portal`: the square west of the magic portal; `jump X Y`: that one.
// C: scripts/oracle/oraclestate.h oracle_stage
fn staged_at(w: &SimulationWorld, line: &str) -> Option<Coord> {
    if let Some((x, y)) = line.strip_prefix("jump ").and_then(|at| at.split_once(' ')) {
        return Some(Coord::new_unchecked(x.parse().ok()?, y.parse().ok()?));
    }
    let mut traps = w.level.traps.iter().filter(|_| line == "beside portal");
    let portal = traps.find(|(_, trap)| trap.trap_type == TrapType::MagicPortal);
    portal.map(|(at, _)| Coord::new_unchecked(at.x - 1, at.y))
}

/// The world played so far, given up for `exp`, the one of the lines. C tells no more of a level
/// she has left: what its monsters saw of the trap she went by is the played world's to say.
// C: trap.c dotrap, its mons_see_trap
pub(super) fn left_behind(
    exp: &mut SimulationWorld,
    played: Option<SimulationWorld>,
    group: &[String],
) -> Option<SimulationWorld> {
    let levels = played.iter().flat_map(|w| &w.stored_levels);
    for (key, level) in levels {
        let of_exp = exp.stored_levels.iter_mut().find(|(k, _)| k == key);
        for (_, a) in of_exp.into_iter().flat_map(|(_, l)| &mut l.monsters) {
            let saw = (level.monsters.iter()).find(|(_, m)| m.mon.m_id == a.mon.m_id);
            a.mon.mtrapseen |= saw.map_or(0, |(_, m)| m.mon.mtrapseen);
        }
    }
    // `mklv` makes its level in the world as it was: the lines of its command already tell of
    // the level made (a bones level's block, its births), and no line has the record and
    // bones files that it reads
    match group.iter().any(|g| g.starts_with("mklv ")) {
        true => played,
        false => in_tutorial(played),
    }
}

/// The world `there` of a hero in the tutorial: what is put aside and the scripts' part of it
/// are in no line of the trace, whose `exp` a command of the driver is given to otherwise.
fn in_tutorial(there: Option<SimulationWorld>) -> Option<SimulationWorld> {
    there.filter(|w| w.progress.tutorial.aside.is_some())
}

/// The new hero made again for each "yes", of C's draws: no line of the trace tells her
/// pack before the first command. `exp` has the number of the next object after her.
// C: allmain.c newgame
pub(super) fn rerolled(exp: &SimulationWorld, group: &[String], draws: &[Draw]) -> SimulationWorld {
    let made = |ident: u32| {
        let mut w = looked(exp);
        w.ident = ident;
        w.attach_soft_tape(draws.to_vec());
        for _ in group.iter().filter(|g| *g == "yn y") {
            w.progress.history.roleplay.numrerolls += 1;
            w.u_init_inventory_attrs();
        }
        w.u_init_skills_discoveries();
        w
    };
    let used = made(0).ident;
    made(exp.ident.saturating_sub(used))
}

/// `mklv NAME [N]`: the level discarded, and the one N below the special level NAME, or
/// level N of the dungeon NAME, made with her off the map.
// C: scripts/oracle/orclevel.h oracle_mklv; cmd.c makemap_prepost
fn mklv(w: &mut SimulationWorld, line: &str, draws: &mut Option<Vec<Draw>>) {
    let mut words = line.split(' ');
    let name = words.next().unwrap_or("");
    let n: i16 = words.next().and_then(|n| n.parse().ok()).unwrap_or(0);
    let Some((branch, depth)) = place_named(w, name, n) else {
        return;
    };
    let left = (w.current_branch, w.depth);
    unmake_monsters(w);
    w.pack_current_level(&[]);
    w.stored_levels.retain(|(k, _)| *k != left);
    w.current_branch = branch;
    w.depth = depth;
    w.level_reached();
    if let Some(hero) = w.arena.actors.get_mut(w.player_id) {
        hero.coord = Coord::new_unchecked(0, 0);
    }
    w.attach_soft_tape(draws.take().unwrap_or_default());
    // the scene's own `noflip` stays in C's `gc.coder` (sp_lev.c create_des_coder)
    w.coder_mut().allow_flips = 0;
    w.mklev(&mut Vec::new());
}

/// The births of the monsters of a level that is made again: each may be born once more. A
/// pet beside her is kept, and its birth with it.
// C: wizcmds.c makemap_unmakemon; dog.c keepdogs
fn unmake_monsters(w: &mut SimulationWorld) {
    let hero = w.hero_coord();
    for mon in w.fmon() {
        if w.arena.actors[mon].is_tame && w.monnear(mon, hero) {
            continue;
        }
        let Some(def) = w.mdat(mon) else {
            continue;
        };
        let (Some(species), unique) = (def.id, mondata::unique_corpstat(def)) else {
            continue;
        };
        if unique {
            w.clear_mvflags(species, G_EXTINCT);
        }
        if let Some(born) = w.births.get_mut(&species) {
            *born = born.saturating_sub(1);
        }
    }
}

// C: scripts/oracle/orclevel.h orc_find_place
fn place_named(w: &SimulationWorld, name: &str, n: i16) -> Option<(BranchId, usize)> {
    let d = &w.dungeon;
    let (dnum, level) = match d.sp_levchn.iter().find(|s| s.proto == name) {
        Some(s) => (s.dlevel.dnum, s.dlevel.dlevel + n),
        None => {
            let named =
                |def: &nethacked_sim::dungeon::DungeonDef| def.dname.replace(' ', "_") == name;
            let i = d.dungeons.iter().position(named)?;
            let last = d.dungeons[i].num_dunlevs;
            (i as i16, if n < 0 { last + 1 + n } else { n })
        }
    };
    Some((*BranchId::ALL.get(dnum as usize)?, level as usize))
}

/// `mkmon KIND X Y FLAGS`: C's lines tell of the monster only after the next
/// command, so the world makes it here with its draws, unless it is there.
// C: scripts/oracle/oraclestate.h oracle_mkmon
fn mkmon(w: &mut SimulationWorld, line: &str, draws: &mut Option<Vec<Draw>>) {
    let words: Vec<i64> = (line.split(' '))
        .filter_map(|word| word.parse().ok())
        .collect();
    let [kind, x, y, flags] = words[..] else {
        return; // `-` is a random one
    };
    let at = Coord::new_unchecked(x as usize, y as usize);
    if w.m_at(at).is_some() {
        return;
    }
    if let Some(draws) = draws.take() {
        w.attach_soft_tape(draws);
    }
    let mut made = w.clone();
    let make = AssertUnwindSafe(|| {
        let flags = MmFlags(flags as u32);
        made.makemon(Some(kind as usize), Some(at), flags, &mut Vec::new());
    });
    // a draw that is not C's: the state lines will bring the monster
    if catch_unwind(make).is_ok() {
        *w = made;
    }
}

/// `set confused N`, `set deaf N`, `set hallu N` between two commands: C's hero line tells of it
/// only after the next one.
// C: scripts/oracle/oraclestate.h, by potion.c make_confused, make_deaf, make_hallucinated
fn set_state(w: &mut SimulationWorld, line: &str) {
    if deeds::option_item(w, line) {
        return;
    }
    if line.starts_with("lost ") {
        return deeds::lose(w, line);
    }
    let Some((state, turns)) = line.split_once(' ') else {
        return;
    };
    if state == "hunger" {
        w.player_nutrition = turns.parse().unwrap_or(w.player_nutrition);
        w.newuhs(false, &mut Vec::new());
        // C `parse()`: the key of the next command sets `multi`, so that a faint ends here
        w.hero.afflictions.transient.helpless = 0;
        return;
    }
    let turns = turns.parse().unwrap_or(0);
    let timers = &mut w.hero.afflictions.transient;
    match state {
        "confused" => timers.confused = turns,
        "hallu" => timers.hallucinating = turns,
        "deaf" => w.set_itimeout(Prop::Deaf, i64::from(turns)),
        _ => {}
    }
}

/// `set hatch L N`: the egg in slot L hatches in N turns.
// C: scripts/oracle/oraclestate.h, of timeout.c start_timer
fn set_hatch(w: &mut SimulationWorld, line: &str) {
    let Some((letter, turns)) = line.split_once(' ') else {
        return;
    };
    let egg = (w.invent().into_iter()).find(|&id| w.inv_letter(id).to_string() == letter);
    let (Some(egg), Ok(turns)) = (egg, turns.parse::<u64>()) else {
        return;
    };
    let target = ObjectTimerTarget::Active(egg);
    w.stop_object_timer(target, ObjectTimerKind::HatchEgg);
    let due = Some(w.scheduler.turn + turns);
    let _ = w.start_object_timer_at(target, ObjectTimerKind::HatchEgg, due);
}

/// A script put her in a form without speed, whose `umovement` is 0 before
/// the command: a game never asks one for a command, and the engine tells
/// the time it took by what it leaves.
pub(super) fn energy_without_speed(actual: &mut SimulationWorld) {
    if actual.scheduler.hero_speed == 0 && actual.scheduler.hero_energy == 0 {
        actual.scheduler.hero_energy = NORMAL_SPEED;
    }
}
