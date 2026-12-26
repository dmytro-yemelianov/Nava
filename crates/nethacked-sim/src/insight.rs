//! The lists and pages the hero asks for (C insight.c): the writer of
//! enlightenment lines, and the commands.

mod achievements;
mod attributes;
mod background;
mod basics;
mod chronicle;
mod deeds;
mod enlightenment;
mod firsts;
mod from_what;
mod page;
mod plight;
mod powers;
mod status;
mod vanquished;
mod weapon;

pub use enlightenment::Enlightenment;
pub use page::{align_str, Final};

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
}
