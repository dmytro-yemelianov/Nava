//! The loop over what `D` drops (C `do.c menu_drop`). A question about one of them stops it,
//! and the answer goes on with the rest.

use nethacked_arena::{ItemId, ItemLocation};
use nethacked_core::energy::NORMAL_SPEED;
use serde::{Deserialize, Serialize};

use crate::events::GameEvent;
use crate::menus::MenuObj;
use crate::question::{PendingQuestion, Said, Then};
use crate::world::SimulationWorld;

/// What the loop still has to drop.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DropRest {
    /// Each with its count (0: all of it).
    pub rest: Vec<(MenuObj, u32)>,
    /// Something dropped before took time.
    pub took: bool,
}

impl SimulationWorld {
    /// The things picked from `D`'s menu, each row one of `items`.
    // C: do.c menu_drop
    pub(crate) fn drop_picked(
        &mut self,
        items: &[MenuObj],
        said: Said,
        events: &mut Vec<GameEvent>,
    ) {
        let rest = said.picked(items);
        self.drop_several(DropRest { rest, took: false }, events);
    }

    /// Drops the carried objects at `picks`, each with its count (0: all).
    // C: do.c menu_drop
    pub(crate) fn drop_picks(&mut self, picks: &[(usize, u32)], events: &mut Vec<GameEvent>) {
        let pack = self.invent();
        let rest = (picks.iter())
            .filter_map(|&(idx, count)| Some((MenuObj::Item(*pack.get(idx)?), count)))
            .collect();
        if self.hero_rooms.ushops[0] != 0 {
            self.sellobj_state(crate::shk::SELL_DELIBERATE);
        }
        self.drop_several(DropRest { rest, took: false }, events);
    }

    /// The loop from where it stands, and the one move it takes. What she had begun is over
    /// only if something was dropped.
    // C: do.c menu_drop, doddrop
    pub(crate) fn drop_several(&mut self, mut run: DropRest, events: &mut Vec<GameEvent>) {
        while !run.rest.is_empty() && self.ending.game.is_none() {
            let (obj, count) = run.rest.remove(0);
            let count = Some(count).filter(|&n| n > 0);
            run.took |= match obj {
                MenuObj::Purse => (self.getobj_gold(count)).is_some_and(|o| self.drop(o, events)),
                MenuObj::Item(obj) if self.carried(obj) => self.menudrop_split(obj, count, events),
                MenuObj::Item(_) => false,
            };
            let Some(rest) = self.hold_drops(run) else {
                return;
            };
            run = rest;
        }
        if self.hero_rooms.ushops[0] != 0 {
            self.sellobj_state(crate::shk::SELL_NORMAL);
        }
        if run.took {
            self.reset_occupations();
            self.scheduler.hero_act(NORMAL_SPEED);
        }
    }

    fn carried(&self, obj: ItemId) -> bool {
        let item = self.arena.items.get(obj);
        item.is_some_and(|i| i.location == ItemLocation::CarriedBy(self.player_id))
    }

    /// Leaves the rest of the loop to the question that a drop asked; without one, gives it
    /// back.
    fn hold_drops(&mut self, run: DropRest) -> Option<DropRest> {
        let held = match &mut self.pending {
            Some(PendingQuestion::Sell(q)) => &mut q.drops,
            Some(PendingQuestion::Ask(q)) => match &mut q.then {
                Then::DropCorpse { drops, .. } => drops,
                _ => return Some(run),
            },
            _ => return Some(run),
        };
        *held = Some(run);
        None
    }

    /// The answer about the petrifying corpse `obj`: a drop goes on from there, and `D` with
    /// what is left.
    // C: do.c drop, better_not_try_to_drop_that
    pub(crate) fn drop_corpse_answered(
        &mut self,
        obj: ItemId,
        drops: Option<DropRest>,
        yes: bool,
        events: &mut Vec<GameEvent>,
    ) {
        let Some(mut run) = drops else {
            if !yes {
                self.command_failed();
            } else if self.dropping_to_sell(|w| w.drop_on(obj, events)) {
                self.scheduler.hero_act(NORMAL_SPEED);
            }
            return;
        };
        run.took |= yes && self.drop_on(obj, events);
        if let Some(run) = self.hold_drops(run) {
            self.drop_several(run, events);
        }
    }
}
