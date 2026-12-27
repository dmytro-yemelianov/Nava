//! The stubs of L3. Each says nothing and moves nothing until its card lands in a file of its
//! own and takes it out of here.

use crate::events::GameEvent;
use crate::world::SimulationWorld;

impl SimulationWorld {
    // C: pager.c dohelp
    pub(crate) fn dohelp(&mut self, events: &mut Vec<GameEvent>) {
        self.entered_stub("dohelp");
        let _ = (events,);
    }

    // C: pager.c dowhatdoes
    pub(crate) fn dowhatdoes(&mut self, events: &mut Vec<GameEvent>) {
        self.entered_stub("dowhatdoes");
        let _ = (events,);
    }

    // C: version.c doversion
    pub(crate) fn doversion(&mut self, events: &mut Vec<GameEvent>) {
        self.entered_stub("doversion");
        let _ = (events,);
    }

    // C: pager.c dohistory
    pub(crate) fn dohistory(&mut self, events: &mut Vec<GameEvent>) {
        self.entered_stub("dohistory");
        let _ = (events,);
    }

    // C: cmd.c do_repeat
    pub(crate) fn do_repeat(&mut self, events: &mut Vec<GameEvent>) {
        self.entered_stub("do_repeat");
        let _ = (events,);
    }

    // C: cmd.c doherecmdmenu
    pub(crate) fn doherecmdmenu(&mut self, events: &mut Vec<GameEvent>) {
        self.entered_stub("doherecmdmenu");
        let _ = (events,);
    }

    // C: cmd.c dotherecmdmenu
    pub(crate) fn dotherecmdmenu(&mut self, events: &mut Vec<GameEvent>) {
        self.entered_stub("dotherecmdmenu");
        let _ = (events,);
    }
}
