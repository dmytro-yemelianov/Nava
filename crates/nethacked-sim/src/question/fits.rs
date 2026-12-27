//! What `getobj`'s callbacks of the throw and the sacrifice say of a thing of the pack.

use nethacked_arena::ItemId;
use nethacked_data::mondata::throws_rocks;
use nethacked_data::{item_skill, ItemKindId as K};
use nethacked_types::ItemClass as C;

use super::GetobjOk;
use crate::screen::hero_form;
use crate::world::SimulationWorld;

impl SimulationWorld {
    // C: dothrow.c throw_ok
    pub fn throw_ok(&self, otmp: ItemId) -> GetobjOk {
        let Some(item) = self.arena.items.get(otmp) else {
            return GetobjOk::Exclude;
        };
        let otyp = self.otyp(otmp);
        // not a candidate if known to be stuck
        if item.obj.bknown && self.welded(Some(otmp)) {
            return GetobjOk::Downplay;
        }
        let wielded = self.uwep() == Some(otmp);
        if (wielded && self.throw_and_return(otmp)) || otyp == Some(K::BOOMERANG) {
            return GetobjOk::Suggest;
        }
        let twoweap_swap = self.uswapwep() == Some(otmp) && self.worn().twoweap();
        if item.quantity == 1 && (wielded || twoweap_swap) {
            return GetobjOk::Downplay;
        }
        let launcher = self.uwep().and_then(|uwep| self.otyp(uwep));
        let uslinging = launcher.and_then(item_skill) == Some(("sling", false));
        let giant = || self.hero.upolyd() && hero_form(self).is_some_and(throws_rocks);
        match item.class {
            C::Weapon if !uslinging => GetobjOk::Suggest,
            C::Gem if uslinging => GetobjOk::Suggest,
            _ if otyp == Some(K::BOULDER) && giant() => GetobjOk::Suggest,
            _ => GetobjOk::Downplay,
        }
    }

    // C: eat.c offer_ok
    pub fn offer_ok(&self, otmp: ItemId) -> GetobjOk {
        let Some(item) = self.arena.items.get(otmp) else {
            return GetobjOk::Exclude;
        };
        let amulet = item.class == C::Amulet;
        if !amulet && item.class != C::Food {
            return GetobjOk::Exclude;
        }
        let otyp = self.otyp(otmp);
        let corpse = item.corpse_species.is_some() || otyp == Some(K::CORPSE);
        let yendor = [Some(K::AMULET_OF_YENDOR), Some(K::FAKE_AMULET_OF_YENDOR)];
        if !corpse && !yendor.contains(&otyp) {
            return GetobjOk::ExcludeSelectable;
        }
        // corpses are downplayed on the Astral Plane, amulets everywhere else
        let astral = self.u_uz() == self.dungeon.topology.astral_level;
        match astral != amulet {
            true => GetobjOk::Downplay,
            false => GetobjOk::Suggest,
        }
    }
}
