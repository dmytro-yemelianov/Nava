//! Worlds of the comfort rules for the tests of `explore`.

use std::sync::Arc;

use nethacked_dungeon::DungeonLevel;
use nethacked_sim::{ActionAst, SimulationWorld};
use nethacked_types::Tile;

use super::walk::{self, at, room};

pub fn comfort(w: &mut SimulationWorld) {
    let mut rules = (*w.ruleset).clone();
    let c = &mut rules.mechanics.comfort;
    (c.explore, c.free_journey_to_nowhere) = (true, true);
    (c.push_boulders_by_count, c.gold_at_journeys_end) = (true, true);
    w.ruleset = Arc::new(rules);
    w.moveloop.debug_mongen = true; // C iflags.debug_mongen: no monster comes
}

/// Two dark rooms, the hero in the first, and a corridor with a bend between them.
pub fn two_rooms() -> SimulationWorld {
    let mut w = room();
    comfort(&mut w);
    w.level = DungeonLevel::new_solid(Tile::Stone);
    for (xs, ys) in [(5..=10, 5..=8), (30..=36, 10..=14)] {
        for x in xs {
            for y in ys.clone() {
                w.level.set_tile(at(x, y), Tile::Room);
            }
        }
    }
    for x in 11..=20 {
        w.level.set_tile(at(x, 6), Tile::Corr);
    }
    for y in 7..=12 {
        w.level.set_tile(at(20, y), Tile::Corr);
    }
    for x in 21..=29 {
        w.level.set_tile(at(x, 12), Tile::Corr);
    }
    walk::put_hero(&mut w, at(6, 6));
    w.vision_recalc();
    w
}

pub fn explore(w: &mut SimulationWorld) -> Vec<String> {
    super::pack::act(w, ActionAst::Explore)
}
