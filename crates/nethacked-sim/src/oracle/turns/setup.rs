//! The world of [`super::replay_turns`] before the first command and after a command of
//! the driver.

use nethacked_data::{props::Prop, MonsterSpeciesId};

use nethacked_core::NORMAL_SPEED;
use nethacked_types::Coord;

use super::super::deeds;
use super::super::{Trace, TraceEvent};
use super::Draw;
use crate::object_timers::{ObjectTimerKind, ObjectTimerTarget};
use crate::world::SimulationWorld;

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

/// No line of a trace names `go.oldcap`: `polymon` has told a
/// hero in another form of her load.
// C: polyself.c polymon, its encumber_msg
pub(super) fn told_of_her_load(w: &mut SimulationWorld) {
    if w.hero.upolyd() {
        w.progress.last_reported_encumbrance = w.hero_encumbrance();
    }
}

/// Whether the log ends at the "Die?" of debug mode: nothing of C's
/// `really_done` is in it.
// C: end.c done
pub(super) fn ends_at_die(t: &Trace) -> bool {
    matches!(t.events.last(), Some(TraceEvent::Ask(q)) if q == "Die?")
}

/// The world after a command of the driver. After `alone` only the angels stay: C tells the
/// monsters it took away only after the next command (scripts/oracle/oraclestate.h), and the
/// same for the egg's time that `set hatch` gives.
pub(super) fn set_up(exp: &SimulationWorld, group: &[String], draws: Vec<Draw>) -> SimulationWorld {
    let mut w = looked(exp);
    if group.iter().any(|g| g == "alone") {
        w.attach_soft_tape(draws);
        let angel = w.species_index(MonsterSpeciesId::ANGEL);
        for mon in w.fmon() {
            if w.monsndx(mon) != angel {
                w.mongone(mon, &mut Vec::new());
            }
        }
        w.dmonsfree();
    }
    for line in group.iter().filter_map(|g| g.strip_prefix("set hatch ")) {
        set_hatch(&mut w, line);
    }
    for line in group.iter().filter_map(|g| g.strip_prefix("set ")) {
        set_state(&mut w, line);
    }
    w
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
