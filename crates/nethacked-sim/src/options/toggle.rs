//! The command that switches autopickup (C options.c `dotogglepickup`).

use nethacked_i18n::Messages;

use crate::events::GameEvent;
use crate::world::{say, SimulationWorld};

impl SimulationWorld {
    /// C `dotogglepickup()`: autopickup goes on or off. It takes no time.
    // C: options.c dotogglepickup
    pub(crate) fn dotogglepickup(&mut self, events: &mut Vec<GameEvent>) {
        self.options.autopickup = !self.options.autopickup;
        let options = &self.options;
        let on = (options.autopickup)
            .then_some((&*options.pickup_types, options.autopickup_exceptions.len()));
        say(events, &Messages::autopickup_toggled(on, self.locale));
    }
}
