//! The altar (do.c `doaltarobj`; cards K1, D3).

use nethacked_arena::ItemId;
use nethacked_i18n::Messages;
use nethacked_types::{Buc, ItemClass};

use crate::events::GameEvent;
use crate::world::{say, SimulationWorld};

impl SimulationWorld {
    /// `id` lands on an altar: the flash of a blessed or a cursed object, or
    /// the line of any other one, shows the hero its blessing. A blind hero
    /// learns nothing.
    // C: do.c doaltarobj
    pub(crate) fn doaltarobj(&mut self, id: ItemId, events: &mut Vec<GameEvent>) {
        if self.blind() {
            return;
        }
        let coin = self.oclass(id) == Some(ItemClass::Coin);
        if coin {
            // coins don't have bless/curse status
            self.arena.items[id].buc = Buc::Uncursed;
        } else if !self.attack.mon_moving {
            // KMH, conduct: not by an object that lands in a monster's move
            let what = self.in_english(|w| w.doname_observe(id));
            let how = format!("eschewed atheism, by dropping {what} on an altar");
            self.livelog_first(self.conducts.gnostic, |_| how);
            self.conducts.gnostic += 1;
        }
        let buc = self.arena.items[id].buc;
        let (what, plural) = (self.doname_observe(id), self.is_plural(id));
        if buc == Buc::Uncursed {
            say(
                events,
                &Messages::lands_on_altar(&what, plural, self.locale),
            );
            if !coin {
                self.arena.items[id].obj.bknown = true; // ok to bypass set_bknown()
            }
        } else {
            let blessed = buc == Buc::Blessed;
            let hue = self.hcolor(if blessed { "amber" } else { "black" });
            let line = Messages::altar_flash(hue, &what, plural, self.locale);
            say(events, &line);
            if !self.hallucination() {
                self.arena.items[id].obj.bknown = true; // ok to bypass set_bknown()
            }
        }
    }
}
