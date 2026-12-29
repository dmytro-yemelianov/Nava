//! `^`: which trap is it that she knows beside her (C `pager.c` `doidtrap`).

use nethacked_i18n::monnam::idtrap::TrapMaker;
use nethacked_i18n::Messages;
use nethacked_types::{Direction, TrapType};

use crate::detect::ttyp_of;
use crate::events::GameEvent;
use crate::trap::pits::is_hole;
use crate::world::{say, SimulationWorld};

impl SimulationWorld {
    /// `^` toward `dir`. It takes no time.
    // C: pager.c doidtrap
    pub(crate) fn doidtrap(&mut self, dir: Direction, events: &mut Vec<GameEvent>) {
        let Some(dir) = self.getdir(dir, events) else {
            self.command_failed();
            return;
        };
        let here = self.hero_coord();
        let at = here.step(dir).unwrap_or(here);
        if let Some(sym) = self.shown_trap_sym(at) {
            let chest = self.trapped_chest_at(ttyp_of(sym), at);
            if chest || self.trapped_door_at(ttyp_of(sym), at) {
                return say(events, Messages::that_is_trapped(chest, self.locale));
            }
        }
        let known = self.level.traps.get(&at).filter(|t| t.tseen);
        let Some((kind, by_her)) = known.map(|t| (t.trap_type, t.madeby_u)) else {
            return say(events, Messages::no_trap_seen_there(self.locale));
        };
        // the ceiling has no hole, and the floor no rock
        let elsewhere = match dir {
            Direction::Up => is_hole(kind),
            Direction::Down => kind == TrapType::RockFall,
            _ => false,
        };
        if elsewhere {
            return say(events, Messages::no_trap_seen_there(self.locale));
        }
        let name = self.trapname(kind);
        let maker = match kind {
            _ if !by_her => TrapMaker::Nobody,
            TrapType::Web => TrapMaker::Woven,
            TrapType::Hole | TrapType::Pit => TrapMaker::Dug,
            _ => TrapMaker::Set,
        };
        say(
            events,
            &Messages::that_is_the_trap(&name, maker, self.locale),
        );
    }
}
