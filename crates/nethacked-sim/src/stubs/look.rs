//! The stubs of L1 and L2. Each says nothing, moves nothing and returns C's "nothing happened" until
//! its card lands in a file of its own and takes it out of here.

#![allow(dead_code)] // the callers are the cards'

use nethacked_arena::ItemId;
use nethacked_types::Coord;

use crate::events::GameEvent;
use crate::world::SimulationWorld;

impl SimulationWorld {
    // C: pager.c dowhatis
    pub(crate) fn dowhatis(&mut self, events: &mut Vec<GameEvent>) -> bool {
        self.entered_stub("dowhatis");
        let _ = (events,);
        false
    }

    // C: pager.c ia_checkfile
    pub(crate) fn ia_checkfile(&mut self, obj: ItemId, events: &mut Vec<GameEvent>) -> bool {
        self.entered_stub("ia_checkfile");
        let _ = (obj, events);
        false
    }

    // C: pager.c add_quoted_engraving
    pub(crate) fn add_quoted_engraving(
        &mut self,
        at: Coord,
        buf: &mut String,
        force: bool,
    ) -> bool {
        self.entered_stub("add_quoted_engraving");
        let _ = (at, buf, force);
        false
    }

    // C: cmd.c dolookaround
    pub(crate) fn dolookaround(&mut self, events: &mut Vec<GameEvent>) -> bool {
        self.entered_stub("dolookaround");
        let _ = (events,);
        false
    }

    // C: pager.c look_all
    pub(crate) fn look_all(&mut self, nearby: bool, do_mons: bool, events: &mut Vec<GameEvent>) {
        self.entered_stub("look_all");
        let _ = (nearby, do_mons, events);
    }

    // C: pager.c look_engrs
    pub(crate) fn look_engrs(&mut self, nearby: bool, events: &mut Vec<GameEvent>) {
        self.entered_stub("look_engrs");
        let _ = (nearby, events);
    }

    // C: pager.c look_traps
    pub(crate) fn look_traps(&mut self, nearby: bool, events: &mut Vec<GameEvent>) {
        self.entered_stub("look_traps");
        let _ = (nearby, events);
    }
}
