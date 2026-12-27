//! The tips the game gives once (C hack.c handle_tip).

use crate::events::GameEvent;
use crate::world::{say, SimulationWorld};
use nethacked_i18n::Messages;

pub use nethacked_i18n::Tip;

impl SimulationWorld {
    /// C `handle_tip(tip)`: the tip, unless the option `tips` is off or it was
    /// given before; whether it was given now.
    // not modelled: TIP_GETPOS, which the look about the map gives (L1)
    // C: hack.c handle_tip
    pub(crate) fn handle_tip(&mut self, tip: Tip, events: &mut Vec<GameEvent>) -> bool {
        if !self.options.tips || self.move_ctx.tips & bit(tip) != 0 {
            return false;
        }
        self.no_tip_of(tip);
        say(events, Messages::tip(tip, self.locale));
        true
    }

    /// The player knows of it: the tip is not given any more.
    // C: `svc.context.tips |= (1 << tip)`
    pub(crate) fn no_tip_of(&mut self, tip: Tip) {
        self.move_ctx.tips |= bit(tip);
    }
}

/// `1 << tip` of context.h's `enum tips`.
fn bit(tip: Tip) -> u32 {
    1 << tip as u32
}
