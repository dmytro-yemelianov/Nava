//! `dochug` of a monster that wants the hero's things.

use nethacked_data::props::intrinsic::FROMOUTSIDE;
use nethacked_data::{MonsterSpeciesId as M, Prop};
use nethacked_types::{Coord, Tile};

use crate::mon_types::MmFlags;
use crate::oracle;
use crate::world::SimulationWorld;

/// It looks for the hero before its tactics and once more after them.
// C: monmove.c dochug
#[test]
fn a_covetous_monster_looks_for_her_twice() {
    let mut w = SimulationWorld::new_with_seed(1);
    w.arena.actors.retain(|id, _| id == w.player_id);
    w.level = nethacked_dungeon::DungeonLevel::new_solid(Tile::Room);
    let here = Coord::new_unchecked(40, 10);
    w.arena.actors[w.player_id].coord = here;
    w.set_intrinsic(Prop::Displaced, FROMOUTSIDE);
    w.vision_recalc();
    let species = w.species_index(M::WIZARD_OF_YENDOR);
    let at = Coord::new_unchecked(10, 10);
    let wiz = w.makemon(species, Some(at), MmFlags::NO_MINVENT, &mut Vec::new());
    let wiz = wiz.unwrap();
    let m = &mut w.arena.actors[wiz].mon;
    (m.mux, m.muy, m.mstrategy) = (0, 0, 0);
    let tape = "rng rn2(4)=1 @set_apparxy monmove.c:2239\n\
                rng rn2(5)=1 @set_apparxy monmove.c:2250\n\
                rng rn2(5)=2 @set_apparxy monmove.c:2251\n\
                rng rn2(5)=1 @tactics wizard.c:413\n\
                rng rn2(4)=0 @set_apparxy monmove.c:2239\n\
                rng rn2(5)=1 @distfleeck monmove.c:538\n";
    w.attach_tape(oracle::draws(&oracle::parse(tape).unwrap()));
    let rules = std::sync::Arc::clone(&w.ruleset);
    let mdat = rules.monster_for_actor(&w.arena.actors[wiz]).unwrap();
    let reach = w.special_actions(wiz, mdat, &mut Vec::new());
    assert!(!reach.unwrap().inrange);
    assert_eq!((w.mux(wiz), w.tape_left()), (here, 0));
}
