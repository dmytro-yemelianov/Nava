//! Pits a ray of digging opens beside the hero's own (dig.c
//! `adj_pit_checks`, `pit_flow`), card D1. `zap_dig` calls both.

use nava_i18n::{AdjPit, Imagined, Messages};
use nava_types::{Coord, Tile, TrapVl};

use super::liquid::liquid_tile;
use crate::events::GameEvent;
use crate::monmove::isok;
use crate::mtravel::is_pit;
use crate::trap::pits::DIRS;
use crate::world::SimulationWorld;

impl SimulationWorld {
    /// C `adj_pit_checks(cc, msg)`: whether a pit may open at `at`, beside
    /// the pit the hero is in; else C's `msg`, if it has one.
    // C: dig.c adj_pit_checks
    pub(crate) fn adj_pit_checks(&mut self, at: Coord) -> Result<(), Option<AdjPit>> {
        // C clears `room->flags` before it reads anything of them: the rock never
        // glows, and no door is closed, so that one is dug away by the pit
        if let Some(sq) = self.level.sq.get_mut(&at) {
            sq.nondiggable = false;
        }
        let plain = self.level.get_tile(at).without_flags();
        if plain != *self.level.get_tile(at) {
            self.level.set_tile(at, plain);
        }
        let why = match self.level.get_tile(at) {
            // this is handled by the caller
            t if t.is_pool() || t.is_lava() => return Err(None),
            t if t.is_wall() => AdjPit::Foundation,
            // dighole() isn't prepared to deal with this case
            Tile::SecretDoor { .. } => AdjPit::Foundation,
            Tile::Tree { .. } => AdjPit::Roots,
            Tile::Stone | Tile::SecretCorr => return Ok(()),
            Tile::IronBars => AdjPit::Bars,
            Tile::Sink { .. } => AdjPit::Plumbing,
            _ if self.on_ladder(at) => AdjPit::Ladder,
            Tile::Fountain { .. } => AdjPit::Supporting("fountain"),
            Tile::Throne { .. } => AdjPit::Supporting("throne"),
            Tile::Altar { .. } => AdjPit::Supporting("altar"),
            Tile::Stairs { .. } | Tile::BranchStairs { .. } => AdjPit::Supporting("stairs"),
            Tile::Drawbridge { open: true, .. } => AdjPit::Supporting("drawbridge"),
            _ => return Ok(()),
        };
        Err(Some(why))
    }

    /// C `pit_flow(trap, filltyp)`: the pit at `at` and all that join it
    /// fill up with the liquid.
    // C: dig.c pit_flow
    pub(crate) fn pit_flow(&mut self, at: Coord, filltyp: i32, events: &mut Vec<GameEvent>) {
        let Some(liquid) = liquid_tile(filltyp) else {
            return;
        };
        let Some(trap) = self.level.traps.get(&at).filter(|t| is_pit(t.trap_type)) else {
            return;
        };
        let joins = match trap.vl {
            TrapVl::Conjoined(sides) => sides,
            _ => 0,
        };
        let loc = self.locale;
        let line = move |seen: Imagined| Messages::flows_from_the_adjacent_pit(seen, loc);
        let fillmsg = (at == self.hero_coord()).then_some(&line as &dyn Fn(_) -> _);
        self.level.set_tile(at, liquid);
        self.liquid_flow(at, filltyp, Some(at), fillmsg, events);
        for (idx, (dx, dy)) in DIRS.into_iter().enumerate() {
            if joins & (1 << idx) != 0 {
                if let Some(next) = isok(at.x as i32 + dx, at.y as i32 + dy) {
                    self.pit_flow(next, filltyp, events);
                }
            }
        }
    }
}
