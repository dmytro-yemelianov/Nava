//! The commands of M8b. Each card gives its arm the call of its C function; until then
//! the command says nothing and takes no time.

use nethacked_core::ActionAst;

use crate::events::GameEvent;
use crate::world::SimulationWorld;

impl SimulationWorld {
    /// The commands of options, menus and help.
    pub(super) fn dispatch_menus(&mut self, action: ActionAst, events: &mut Vec<GameEvent>) {
        match action {
            ActionAst::Options => self.ask_option(),
            ActionAst::DropSome { picks } => self.drop_picks(&picks, events),
            // P1: dotogglepickup; P2: doddrop; I2: doprgold, dowipe, itemactions
            ActionAst::TogglePickup
            | ActionAst::DropTypes
            | ActionAst::ShowGold
            | ActionAst::Wipe
            | ActionAst::ItemMenu(_) => {}
            // L2: dolookaround; L3: the rest
            ActionAst::LookAround
            | ActionAst::Help
            | ActionAst::WhatDoes
            | ActionAst::VersionShort
            | ActionAst::History
            | ActionAst::Repeat
            | ActionAst::HereMenu
            | ActionAst::ThereMenu => {}
            // taken apart before the dispatch
            other => debug_assert!(false, "{other:?} is not a command of a menu"),
        }
    }
}
