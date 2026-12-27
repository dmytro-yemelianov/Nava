//! The stubs of I2. Each says nothing, moves nothing and returns C's "nothing happened" until
//! its card lands in a file of its own and takes it out of here.

#![allow(dead_code)] // the callers are the cards'

use nethacked_arena::{ActorId, ItemId};

use crate::events::GameEvent;
use crate::world::SimulationWorld;

impl SimulationWorld {
    // C: invent.c display_minventory
    pub(crate) fn display_minventory(
        &mut self,
        mon: ActorId,
        dflags: u32,
        title: Option<&str>,
        events: &mut Vec<GameEvent>,
    ) -> Option<ItemId> {
        self.entered_stub("display_minventory");
        let _ = (mon, dflags, title, events);
        None
    }

    // C: cmd.c do_reqmenu
    pub(crate) fn do_reqmenu(&mut self, events: &mut Vec<GameEvent>) -> bool {
        self.entered_stub("do_reqmenu");
        let _ = (events,);
        false
    }

    // C: invent.c doprgold
    pub(crate) fn doprgold(&mut self, events: &mut Vec<GameEvent>) -> bool {
        self.entered_stub("doprgold");
        let _ = (events,);
        false
    }

    // C: do.c dowipe
    pub(crate) fn dowipe(&mut self, events: &mut Vec<GameEvent>) -> bool {
        self.entered_stub("dowipe");
        let _ = (events,);
        false
    }

    // C: do_wear.c ia_dotakeoff
    pub(crate) fn ia_dotakeoff(&mut self, events: &mut Vec<GameEvent>) -> bool {
        self.entered_stub("ia_dotakeoff");
        let _ = (events,);
        false
    }

    // C: iactions.c itemactions
    pub(crate) fn itemactions(&mut self, obj: ItemId, events: &mut Vec<GameEvent>) -> bool {
        self.entered_stub("itemactions");
        let _ = (obj, events);
        false
    }

    // C: do_wear.c remarm_swapwep
    pub(crate) fn remarm_swapwep(&mut self, events: &mut Vec<GameEvent>) -> bool {
        self.entered_stub("remarm_swapwep");
        let _ = (events,);
        false
    }
}
