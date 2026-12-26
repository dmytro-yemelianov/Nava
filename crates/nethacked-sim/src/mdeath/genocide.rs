//! What a genocide does to the level (C mon.c `kill_genocided_monsters`).

use nethacked_arena::ItemLocation;
use nethacked_data::ItemKindId as K;

use super::NC_SHOW_MSG;
use crate::events::GameEvent;
use crate::world::SimulationWorld;

impl SimulationWorld {
    /// The genocided monsters of the level die, a shapechanger of a kind that
    /// is gone whatever its form; one that only looks like a dead kind takes
    /// another form. The eggs of a dead kind do not hatch.
    // C: mon.c kill_genocided_monsters
    pub(crate) fn kill_genocided_monsters(&mut self, events: &mut Vec<GameEvent>) {
        for mtmp in self.fmon() {
            if self.deadmonster(mtmp) {
                continue;
            }
            let cham = self.cham_of(mtmp);
            let kill_cham = cham.is_some_and(|c| self.is_genod(c));
            let dead_kind = self.monsndx(mtmp).is_some_and(|m| self.is_genod(m));
            if !dead_kind && !kill_cham {
                continue;
            }
            if cham.is_some() && !kill_cham {
                self.newcham(mtmp, None, NC_SHOW_MSG, false, events);
            } else {
                self.mondead(mtmp, events);
            }
        }
        self.kill_eggs();
    }

    /// The eggs of the hero, the level, its monsters and what migrates, in
    /// their containers too.
    // C: mon.c kill_eggs
    fn kill_eggs(&mut self) {
        let eggs = self.arena.items.iter().filter(|(id, item)| {
            item.location != ItemLocation::Limbo && self.otyp(*id) == Some(K::EGG)
        });
        let dead = eggs.filter(|(id, _)| {
            let of = self.corpsenm(*id);
            of.is_some_and(|m| self.dead_species(m, true))
        });
        let dead: Vec<_> = dead.map(|(id, _)| id).collect();
        for egg in dead {
            self.kill_egg(egg);
        }
    }
}
