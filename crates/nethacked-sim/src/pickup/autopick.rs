//! What automatic pickup takes (C pickup.c `autopick`): the options `pickup_types`,
//! `pickup_thrown`, `pickup_stolen`, `dropped_nopick` and the exceptions decide.

use nethacked_arena::{HowLost, ItemId, ItemLocation};
use nethacked_i18n::{grammar, objnam};
use nethacked_types::Locale;

use crate::world::SimulationWorld;

impl SimulationWorld {
    /// C `autopick(olist, follow, &pick_list)`: what autopickup takes of `from`, each with
    /// its count.
    // C: pickup.c autopick
    pub(super) fn autopick(&mut self, from: &[ItemId]) -> Vec<(ItemId, u32)> {
        let mut picks = Vec::new();
        for (nth, &obj) in from.iter().enumerate() {
            // whether the square is a shop's is asked once per autopickup
            if self.autopick_testobj(obj, nth == 0) {
                picks.push((obj, self.arena.items[obj].quantity));
            }
        }
        picks
    }

    /// C `autopick_testobj(otmp, calc_costly)`: whether autopickup takes `obj`. Whether it
    /// lies in a shop is found out with `calc_costly`, and kept for the calls after it.
    // C: pickup.c autopick_testobj
    pub(crate) fn autopick_testobj(&mut self, obj: ItemId, calc_costly: bool) -> bool {
        if calc_costly {
            let costly = match self.arena.items[obj].location {
                ItemLocation::Floor(at) => self.costly_spot(at),
                _ => false,
            };
            self.move_ctx.told.costly = costly;
        }
        let item = &self.arena.items[obj];
        // first check: reject if an unpaid item in a shop
        if self.move_ctx.told.costly && !item.obj.no_charge {
            return false;
        }
        // or if it's in use, such as a bag of holding blowing up
        if item.obj.in_use {
            return false;
        }
        // these override pickup_types and the exceptions
        match item.obj.how_lost {
            HowLost::Thrown if self.options.pickup_thrown => return true,
            HowLost::Stolen if self.options.pickup_stolen => return true,
            HowLost::Dropped if self.options.dropped_nopick => return false,
            HowLost::Exploding => return false,
            _ => {}
        }
        let types = &self.options.pickup_types;
        let pickit = types.is_empty() || types.contains(item.class.symbol());
        self.check_autopickup_exceptions(obj).unwrap_or(pickit)
    }

    /// C `check_autopickup_exceptions(obj)`: whether the first exception that matches C's
    /// name of `obj`, in the singular, takes it; `None` when none does.
    // C: pickup.c check_autopickup_exceptions
    fn check_autopickup_exceptions(&mut self, obj: ItemId) -> Option<bool> {
        if self.options.autopickup_exceptions.is_empty() {
            return None;
        }
        self.observe_for_name(obj);
        let name = objnam::doname(&self.obj_view_unobserved(obj), Locale::En);
        let name = grammar::makesingular(&name);
        let list = &self.options.autopickup_exceptions;
        list.iter().find(|ape| ape.matches(&name)).map(|a| a.grab)
    }
}
