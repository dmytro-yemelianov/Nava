//! The stubs of P1 and P2. Each says nothing, moves nothing and returns C's "nothing happened" until
//! its card lands in a file of its own and takes it out of here.

#![allow(dead_code)] // the callers are the cards'

use nethacked_arena::ItemId;

use crate::events::GameEvent;
use crate::world::SimulationWorld;

impl SimulationWorld {
    // C: pickup.c autopick
    pub(crate) fn autopick(&mut self, from: &[ItemId]) -> Vec<(ItemId, u32)> {
        self.entered_stub("autopick");
        let _ = (from,);
        Vec::new()
    }

    // C: pickup.c deferred_decor
    pub(crate) fn deferred_decor(&mut self, setup: bool, events: &mut Vec<GameEvent>) {
        self.entered_stub("deferred_decor");
        let _ = (setup, events);
    }

    // C: pickup.c describe_decor
    pub(crate) fn describe_decor(&mut self, events: &mut Vec<GameEvent>) -> bool {
        self.entered_stub("describe_decor");
        let _ = (events,);
        false
    }

    // C: options.c dotogglepickup
    pub(crate) fn dotogglepickup(&mut self, events: &mut Vec<GameEvent>) -> bool {
        self.entered_stub("dotogglepickup");
        let _ = (events,);
        false
    }

    // C: pickup.c force_decor
    pub(crate) fn force_decor(&mut self, via_probing: bool, events: &mut Vec<GameEvent>) {
        self.entered_stub("force_decor");
        let _ = (via_probing, events);
    }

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
