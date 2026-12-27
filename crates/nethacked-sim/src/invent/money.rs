//! `$`: how much gold the hero knows that she has (C `doprgold`).

use nethacked_i18n::Messages;

use crate::events::GameEvent;
use crate::world::{say, SimulationWorld};

impl SimulationWorld {
    /// It counts the containers she has looked into, and tells of her shops. After `m`
    /// the frontend shows the inventory's row of `$` (`dispinv_with_action`), whose pick
    /// is `GoldUse::Menu`.
    // C: invent.c doprgold
    pub fn doprgold(&mut self, events: &mut Vec<GameEvent>) {
        let (umoney, hmoney) = (self.money_cnt(), self.hidden_gold(false));
        let line = if self.options.verbose {
            let mut unit = |amount| match amount {
                0 => String::new(),
                n => self.currency(n),
            };
            let gold = unit(umoney);
            let hidden = match umoney {
                0 => unit(hmoney),
                _ => String::new(),
            };
            Messages::your_wallet((umoney, &gold), (hmoney, &hidden), self.locale)
        } else {
            let total = umoney + hmoney;
            let unit = match total {
                0 => String::new(),
                n => self.currency(n),
            };
            Messages::carrying_in_all(total, &unit, self.locale)
        };
        say(events, &line);
        self.shopper_financial_report(events);
    }
}
