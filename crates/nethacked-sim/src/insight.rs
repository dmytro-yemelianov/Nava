//! The lists and pages the hero asks for (C insight.c): the writer of
//! enlightenment lines, and the commands.

mod achievements;
mod chronicle;
mod deeds;
mod enlightenment;
mod firsts;
mod vanquished;

pub use enlightenment::Enlightenment;

use nethacked_core::ActionAst;

use crate::events::GameEvent;
use crate::world::SimulationWorld;

impl SimulationWorld {
    /// `#attributes`, `#conduct`, `#vanquished`, `#chronicle`: none takes
    /// time.
    // C: insight.c doattributes, doconduct, dovanquished, do_gamelog
    pub(crate) fn dispatch_pages(
        &mut self,
        action: ActionAst,
        menu: bool,
        events: &mut Vec<GameEvent>,
    ) {
        match action {
            ActionAst::Attributes => self.doattributes(events),
            ActionAst::Conduct => self.doconduct(events),
            ActionAst::Vanquished => self.dovanquished(menu, events),
            ActionAst::Chronicle => self.do_gamelog(events),
            other => debug_assert!(false, "{other:?} is not a page"),
        }
    }

    // not modelled: doattributes, the page of enlightenment (M8)
    fn doattributes(&mut self, _events: &mut [GameEvent]) {
        self.entered_stub("doattributes");
    }
}
