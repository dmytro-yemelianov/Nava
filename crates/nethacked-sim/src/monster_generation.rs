//! The random monster of a turn (C allmain.c).

use crate::events::GameEvent;
use crate::mon_types::MmFlags;
use crate::world::SimulationWorld;

impl SimulationWorld {
    /// C `maybe_generate_rnd_mon`: one chance (rarer above the Castle than below it,
    /// commonest for a demigod) of a random monster at a random spot out of the
    /// hero's sight.
    // C: allmain.c maybe_generate_rnd_mon
    pub(crate) fn maybe_generate_rnd_mon(&mut self, events: &mut Vec<GameEvent>) {
        let castle = self.dungeon.topology.stronghold_level;
        let deep = self.cur_depth() > self.depth(castle);
        let chances = self.ruleset.mechanics.generation;
        let one_in = match (self.plight.uevent.udemigod, deep) {
            (true, _) => chances.new_monster_demigod_one_in,
            (_, true) => chances.new_monster_below_castle_one_in,
            _ => chances.new_monster_one_in,
        };
        if self.rn2(one_in) == 0 {
            self.makemon(None, None, MmFlags::NONE, events);
        }
    }
}
