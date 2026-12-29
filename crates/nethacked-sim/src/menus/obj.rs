//! What a menu of C's `pickup.c` lists: an item, or the hero's gold, which is
//! an object of C's pack and a number of the engine's.

use nethacked_arena::ItemId;
use nethacked_data::{RoleId, WornMask};
use nethacked_types::{Buc, ItemClass};
use serde::{Deserialize, Serialize};

use crate::world::SimulationWorld;

/// An object of a menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MenuObj {
    /// The hero's gold: one stack, uncursed, with the letter `$`.
    Purse,
    Item(ItemId),
}

impl SimulationWorld {
    /// C `gi.invent`: the hero's gold, if she has any, and the carried items.
    pub fn menu_pack(&self) -> Vec<MenuObj> {
        let purse = (self.player_gold > 0).then_some(MenuObj::Purse);
        let items = self.invent().into_iter().map(MenuObj::Item);
        purse.into_iter().chain(items).collect()
    }
}

impl MenuObj {
    /// The item; none for the gold.
    pub fn item(self) -> Option<ItemId> {
        match self {
            Self::Purse => None,
            Self::Item(id) => Some(id),
        }
    }

    pub fn class(self, w: &SimulationWorld) -> ItemClass {
        let item = |id| w.arena.items.get(id);
        self.item().map_or(ItemClass::Coin, |id| {
            item(id).map_or(ItemClass::Illegal, |item| item.class)
        })
    }

    pub fn quan(self, w: &SimulationWorld) -> u32 {
        let quan = |id| w.arena.items.get(id).map_or(0, |item| item.quantity);
        self.item().map_or(w.player_gold, quan)
    }

    pub fn letter(self, w: &SimulationWorld) -> char {
        self.item().map_or('$', |id| w.inv_letter(id))
    }

    /// C `doname`, which observes the object.
    pub fn doname(self, w: &mut SimulationWorld) -> String {
        match self {
            Self::Purse => w.purse_name_observe().unwrap_or_default(),
            Self::Item(id) => w.doname_observe(id),
        }
    }

    /// C `doname_with_price`: [`Self::doname`], and the price a shop's goods show.
    // C: objnam.c doname_with_price
    pub fn priced_name(self, w: &mut SimulationWorld) -> String {
        let name = self.doname(w);
        match self.item() {
            Some(id) if !w.is_unpaid(id) => {
                w.record_shown_price(id, true);
                w.doname_with_price(id)
            }
            _ => name,
        }
    }

    /// C `is_worn`: worn, wielded or readied.
    // C: invent.c is_worn
    pub fn is_worn(self, w: &SimulationWorld) -> bool {
        let mask = WornMask::W_ARMOR.0 | WornMask::W_ACCESSORY.0 | WornMask::W_WEAPONS.0;
        let worn = |id| w.owornmask(id).intersects(WornMask(mask));
        self.item().is_some_and(worn)
    }

    /// C `obj->pickup_prev`.
    pub fn justpicked(self, w: &SimulationWorld) -> bool {
        let picked = |id| w.arena.items.get(id).is_some_and(|i| i.obj.pickup_prev);
        self.item().map_or(w.progress.purse_picked, picked)
    }

    /// How many unpaid objects it is and holds. Gold is never unpaid.
    // C: invent.c count_unpaid
    pub fn count_unpaid(self, w: &SimulationWorld) -> usize {
        let count = |id| usize::try_from(w.count_unpaid(&[id])).unwrap_or(0);
        self.item().map_or(0, count)
    }

    /// The letter of what the hero knows of its curse: `X` for nothing. Coins are uncursed,
    /// or unknown with the option `goldX`. A Cleric always knows it.
    // C: invent.c count_buc; pickup.c allow_category
    pub fn bucx(self, w: &SimulationWorld) -> char {
        let coins = match w.options.gold_x {
            true => 'X',
            false => 'U',
        };
        match self.item().and_then(|id| w.arena.items.get(id)) {
            None => coins,
            Some(i) if i.class == ItemClass::Coin => coins,
            Some(i) if !i.obj.bknown && !w.role_is(RoleId::Priest) => 'X',
            Some(i) if i.buc == Buc::Blessed => 'B',
            Some(i) if i.buc == Buc::Cursed => 'C',
            _ => 'U',
        }
    }
}
