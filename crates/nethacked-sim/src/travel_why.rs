//! Why a journey cannot have come to its square, from what the hero knows of the map.

use nethacked_data::symbols::cmap::{S_stone, S_trwall, S_vwall};
use nethacked_types::Coord;

use crate::run::UDir;
use crate::travel::TRAVP_VALID;
use crate::world::SimulationWorld;

/// What keeps a journey from a square.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unreached {
    Wall,
    Rock,
    Unseen,
    /// The search of travel's path finds none.
    NoWay,
}

impl SimulationWorld {
    /// What keeps a journey of the hero from `to`; `None` when the map has a way there.
    pub fn why_unreached(&self, to: Coord) -> Option<Unreached> {
        if self.level.seenv(to) == 0 && !self.level.memory.contains_key(&to) {
            return Some(Unreached::Unseen);
        }
        match self.cmap_shown(to).or_else(|| self.cmap_remembered(to)) {
            Some(sym) if sym == S_stone => return Some(Unreached::Rock),
            Some(sym) if (S_vwall..=S_trwall).contains(&sym) => return Some(Unreached::Wall),
            _ => {}
        }
        // the search marks the travel map: it is made on a copy
        let mut probe = self.clone();
        (probe.hero_rooms.tx, probe.hero_rooms.ty) = (to.x as i16, to.y as i16);
        (probe.move_ctx.run, probe.move_ctx.travel) = (8, true);
        (probe.move_ctx.travel1, probe.move_ctx.travelmap) = (false, None);
        let found = probe.findtravelpath(TRAVP_VALID, &mut UDir::default(), &mut Vec::new());
        (!found).then_some(Unreached::NoWay)
    }
}
