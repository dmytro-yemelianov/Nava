//! The stubs of W1 and W2. Each says nothing, moves nothing and returns C's "nothing happened" until
//! its card lands in a file of its own and takes it out of here.

#![allow(dead_code)] // the callers are the cards'

use nethacked_arena::ItemId;

use crate::events::GameEvent;
use crate::world::SimulationWorld;

impl SimulationWorld {
    // C: cmd.c help_dir
    pub(crate) fn help_dir(
        &mut self,
        sym: char,
        spkey: u8,
        msg: &str,
        events: &mut Vec<GameEvent>,
    ) -> bool {
        self.entered_stub("help_dir");
        let _ = (sym, spkey, msg, events);
        false
    }

    // C: do_wear.c better_not_take_that_off
    pub(crate) fn better_not_take_that_off(
        &mut self,
        obj: ItemId,
        events: &mut Vec<GameEvent>,
    ) -> bool {
        self.entered_stub("better_not_take_that_off");
        let _ = (obj, events);
        false
    }

    // C: invent.c reroll_menu
    pub(crate) fn reroll_menu(&mut self) -> bool {
        self.entered_stub("reroll_menu");
        false
    }
}
