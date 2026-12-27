//! The stubs of P2. Each says nothing, moves nothing and returns C's "nothing happened" until
//! its card lands in a file of its own and takes it out of here.

#![allow(dead_code)] // the callers are the cards'

use nethacked_arena::ItemId;

use crate::events::GameEvent;
use crate::world::SimulationWorld;

impl SimulationWorld {
    // C: do.c better_not_try_to_drop_that
    pub(crate) fn better_not_try_to_drop_that(
        &mut self,
        obj: ItemId,
        events: &mut Vec<GameEvent>,
    ) -> bool {
        self.entered_stub("better_not_try_to_drop_that");
        let _ = (obj, events);
        false
    }

    // C: do.c doddrop
    pub(crate) fn doddrop(&mut self, events: &mut Vec<GameEvent>) -> bool {
        self.entered_stub("doddrop");
        let _ = (events,);
        false
    }
}
