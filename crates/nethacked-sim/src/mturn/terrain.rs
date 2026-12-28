//! What the terrain owes a monster that changed where it stands: polymorphed
//! or raised over water or lava (C mon.c `maybe_set_terrain_effects`,
//! `terrain_effects`).

use nethacked_arena::ActorId;
use nethacked_data::mondata::{cant_drown, is_floater, is_flyer};
use nethacked_types::Tile;

use crate::events::GameEvent;
use crate::mtravel::{CANDROWN_VS_LIQUID, NONFLYER_VS_LIQUID, TERRAIN_FALLOUT_MASK};
use crate::world::SimulationWorld;

impl SimulationWorld {
    /// C `maybe_set_terrain_effects(mon, olddata)`: `mon`, in a new form or
    /// raised, is marked when it is in a liquid that it is not above, or in
    /// which it can drown. No caller reads whether it changed, for which alone
    /// C takes the old form.
    // C: mon.c maybe_set_terrain_effects
    pub(crate) fn maybe_set_terrain_effects(&mut self, mon: ActorId) {
        let Some(mdat) = self.mdat(mon) else {
            return;
        };
        let (aloft, drowns) = (is_flyer(mdat) || is_floater(mdat), !cant_drown(mdat));
        let at = self.arena.actors[mon].coord;
        let tile = self.level.get_tile(at);
        let liquid = self.is_pool(at)
            || self.is_waterlevel()
            || tile.is_lava()
            || matches!(tile, Tile::Fountain { .. });
        if !liquid {
            return;
        }
        let rider_aloft = self.is_usteed(mon) && (self.flying() || self.levitation());
        let mut marks = 0;
        if !aloft || rider_aloft {
            marks |= NONFLYER_VS_LIQUID;
        }
        if drowns {
            marks |= CANDROWN_VS_LIQUID;
        }
        self.arena.actors[mon].mon.mstate |= marks;
        self.attack.pending_terrain_effects |= marks;
    }

    /// C `terrain_effects()`: the liquid acts on each monster marked, at the
    /// start of the monsters' turn.
    // C: mon.c terrain_effects; its caller in allmain.c moveloop_core
    pub(crate) fn terrain_effects(&mut self, events: &mut Vec<GameEvent>) {
        if self.attack.pending_terrain_effects == 0 {
            return;
        }
        for mon in self.fmon() {
            let marked = |w: &Self| {
                let m = w.arena.actors.get(mon);
                m.is_some_and(|m| m.mon.mstate & TERRAIN_FALLOUT_MASK != 0)
            };
            if marked(self) && !self.deadmonster(mon) {
                self.minliquid(mon, true, events);
            }
            // always, even of a dead one
            if let Some(m) = self.arena.actors.get_mut(mon) {
                m.mon.mstate &= !TERRAIN_FALLOUT_MASK;
            }
        }
        self.attack.pending_terrain_effects = 0;
    }

    /// `mon` comes with its level: the marks it was left with are owed again.
    // C: part of restore.c getlev
    pub(crate) fn terrain_effects_again(&mut self, mon: ActorId) {
        let marks = self.arena.actors[mon].mon.mstate & TERRAIN_FALLOUT_MASK;
        self.attack.pending_terrain_effects |= marks;
    }
}
