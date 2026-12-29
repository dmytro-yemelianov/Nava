//! The commands of M8b. Each card gives its arm the call of its C function; until then
//! the command says nothing and takes no time.

use nethacked_core::ActionAst;

use crate::events::GameEvent;
use crate::world::SimulationWorld;

impl SimulationWorld {
    /// The commands of options, menus and help.
    pub(super) fn dispatch_menus(
        &mut self,
        action: ActionAst,
        menu_requested: bool,
        events: &mut Vec<GameEvent>,
    ) {
        match action {
            ActionAst::Options => self.ask_option(),
            ActionAst::DropSome { picks } => self.drop_picks(&picks, events),
            ActionAst::TogglePickup => {
                self.dotogglepickup(events);
            }
            ActionAst::DropTypes => {
                self.doddrop(events);
            }
            ActionAst::ShowGold => {
                self.doprgold(events);
            }
            ActionAst::Wipe => {
                self.dowipe(events);
                self.command_time(true);
            }
            ActionAst::ItemMenu(index) => {
                if let Some(&obj) = self.invent().get(index) {
                    self.itemactions(obj);
                }
            }
            // `m` twice
            ActionAst::Request(_) => self.do_reqmenu(events),
            ActionAst::LookAround => {
                self.dolookaround(events);
            }
            ActionAst::LookHere => {
                let from = events.len();
                let (at, lines) = self.dolook(events);
                let lines = lines.into_iter();
                events.splice(at..at, lines.map(|text| GameEvent::LogMessage { text }));
                self.urgent_from(from, events); // hide_unhide_msgtypes
            }
            ActionAst::WhatIs => self.dowhatis(events),
            ActionAst::Glance(at) => self.doquickwhatis(at, events),
            ActionAst::Help => self.dohelp(),
            ActionAst::WhatDoes => self.dowhatdoes(events),
            ActionAst::VersionShort => self.doversion(menu_requested, events),
            ActionAst::History => self.dohistory(events),
            ActionAst::Repeat => self.do_repeat(events),
            ActionAst::HereMenu => self.doherecmdmenu(events),
            ActionAst::ThereMenu => self.dotherecmdmenu(),
            ActionAst::ExploreMode => self.enter_explore_mode(events),
            // taken apart before the dispatch
            other => debug_assert!(false, "{other:?} is not a command of a menu"),
        }
    }
}
