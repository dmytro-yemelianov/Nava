//! What NetHack 5.0.1 changed of the monsters: the liquid under one in a new form, the
//! corpse that petrifies it, and the scroll of one that others hem in (mon.c, muse.c).

#[path = "support/one_hero.rs"]
mod one_hero;
#[path = "support/made.rs"]
mod support_made;
#[path = "support/walk.rs"]
mod walk;

use nethacked_arena::{ActorId, CorpseSpecies};
use nethacked_data::{ItemKindId as K, MonsterSpeciesId as M};
use nethacked_sim::{ActionAst, SimulationWorld};
use nethacked_types::Tile;

use walk::{at, give, room, spawn};

/// `mon` takes the form `to` in the hero's turn.
fn change(w: &mut SimulationWorld, mon: ActorId, to: M) {
    let is = |d: &nethacked_data::MonsterDef| d.id == Some(to);
    let to = w.ruleset.monsters.iter().position(is);
    assert!(w.newcham(mon, to, 0, false, &mut Vec::new()));
}

/// A bat over the water far from the hero, made a jackal.
fn jackal_in_water() -> SimulationWorld {
    let mut w = room();
    let sea = at(28, 14);
    w.level.set_tile(sea, Tile::Pool);
    let bat = spawn(&mut w, M::BAT, sea);
    change(&mut w, bat, M::JACKAL);
    assert_eq!(w.fmon(), [bat], "the change itself does not drown it");
    w
}

// C: mon.c maybe_set_terrain_effects, terrain_effects
#[test]
fn a_flyer_that_becomes_a_walker_over_water_drowns_before_it_moves() {
    let mut w = jackal_in_water();
    w.step_player_action(ActionAst::Wait);
    assert!(w.fmon().is_empty());
}

// C: restore.c getlev
#[test]
fn the_water_waits_for_a_monster_whose_level_she_leaves_at_once() {
    let mut w = jackal_in_water();
    let here = w.hero_coord();
    support_made::stairs_at(&mut w, here, false);
    w.level.stairs_down = here;
    w.step_player_action(ActionAst::Descend);
    assert_eq!(w.depth, 2);
    let (up, pid) = (w.level.stairs_up, w.player_id);
    w.arena.actors[pid].coord = up;
    w.step_player_action(ActionAst::Ascend);
    assert_eq!(w.depth, 1);
    let jackals = w.fmon().into_iter();
    let jackals = jackals.filter(|&m| w.arena.actors[m].coord == at(28, 14));
    assert_eq!(jackals.count(), 0);
}

// C: mon.c newcham (mselftouch)
#[test]
fn a_new_form_that_its_own_corpse_petrifies_is_dead() {
    let mut w = room();
    let golem = spawn(&mut w, M::STONE_GOLEM, at(28, 14));
    let corpse = give(&mut w, golem, K::CORPSE);
    w.arena.items[corpse].corpse_species = Some(CorpseSpecies::Vanilla(
        nethacked_data::MonsterSpeciesId::COCKATRICE,
    ));
    w.arena.actors[golem].mon.mw = Some(corpse);
    change(&mut w, golem, M::HILL_ORC);
    assert_eq!(w.arena.actors[golem].hp, 0);
}

// C: muse.c find_defensive, m_blocked_by_monsters
#[test]
fn a_monster_that_others_hem_in_keeps_its_scroll() {
    let mut w = room();
    let orc = spawn(&mut w, M::HILL_ORC, at(5, 5));
    give(&mut w, orc, K::SCR_TELEPORTATION);
    for beside in [at(6, 5), at(5, 6)] {
        spawn(&mut w, M::HILL_ORC, beside);
    }
    assert!(w.find_defensive(orc, true), "<6,6> is free");
    let last = spawn(&mut w, M::HILL_ORC, at(6, 6));
    assert!(!w.find_defensive(orc, true));
    // three sessile ones are no better than walls
    for m in w.fmon().into_iter().filter(|&m| m != orc) {
        change(&mut w, m, M::LICHEN);
    }
    assert!(!w.find_defensive(orc, true), "a lichen creeps");
    assert!(w.fmon().contains(&last));
    for m in w.fmon().into_iter().filter(|&m| m != orc) {
        change(&mut w, m, M::BROWN_MOLD);
    }
    assert!(w.find_defensive(orc, true));
}
