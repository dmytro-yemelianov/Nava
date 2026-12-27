//! The loop over the picks of `D` (C `do.c menu_drop`). A shopkeeper's offer stops
//! it, and the answer goes on with the rest.

use nethacked_arena::{ItemId, ItemLocation};
use nethacked_core::energy::NORMAL_SPEED;
use serde::{Deserialize, Serialize};

use crate::events::GameEvent;
use crate::question::{PendingQuestion, Said};
use crate::world::SimulationWorld;

/// What the loop still has to drop.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DropRest {
    /// Each with its count (0: all of it).
    pub rest: Vec<(ItemId, u32)>,
    /// Something dropped before took time.
    pub took: bool,
}

impl SimulationWorld {
    /// The things picked from `D`'s menu, each row one of `items`.
    // C: do.c menu_drop
    pub(crate) fn drop_picked(
        &mut self,
        items: &[ItemId],
        said: Said,
        events: &mut Vec<GameEvent>,
    ) {
        let Said::Picks(picks) = said else {
            return;
        };
        let pack = self.invent();
        let picks: Vec<_> = (picks.iter())
            .filter_map(|&(row, count)| {
                let item = items.get(row)?;
                Some((pack.iter().position(|o| o == item)?, count))
            })
            .collect();
        self.drop_picks(&picks, events);
    }

    /// Drops the carried objects at `picks`, each with its count (0: all).
    // not modelled: better_not_try_to_drop_that's question (P2)
    // C: do.c menu_drop
    pub(crate) fn drop_picks(&mut self, picks: &[(usize, u32)], events: &mut Vec<GameEvent>) {
        let pack = self.invent();
        let rest = (picks.iter())
            .filter_map(|&(idx, count)| pack.get(idx).map(|&o| (o, count)))
            .collect();
        if self.hero_rooms.ushops[0] != 0 {
            self.sellobj_state(crate::shk::SELL_DELIBERATE);
        }
        self.drop_several(DropRest { rest, took: false }, events);
    }

    /// The loop from where it stands, and the one move it takes.
    // C: do.c menu_drop
    pub(crate) fn drop_several(&mut self, mut run: DropRest, events: &mut Vec<GameEvent>) {
        while !run.rest.is_empty() && self.ending.game.is_none() {
            let (obj, count) = run.rest.remove(0);
            let carried = (self.arena.items.get(obj))
                .is_some_and(|i| i.location == ItemLocation::CarriedBy(self.player_id));
            if !carried {
                continue;
            }
            let count = Some(count).filter(|&n| n > 0);
            let Some((obj, _)) = self.getobj_split(obj, count) else {
                continue;
            };
            run.took |= self.drop(obj, events);
            if let Some(PendingQuestion::Sell(q)) = &mut self.pending {
                q.drops = Some(run);
                return;
            }
        }
        if self.hero_rooms.ushops[0] != 0 {
            self.sellobj_state(crate::shk::SELL_NORMAL);
        }
        self.reset_occupations();
        if run.took {
            self.scheduler.hero_act(NORMAL_SPEED);
        }
    }
}
