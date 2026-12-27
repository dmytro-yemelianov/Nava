//! The order of the objects in a menu (C `sortloot`, invent.c:618).

use std::cmp::Reverse;

use nethacked_arena::ItemId;
use nethacked_data::ItemKindId as K;
use nethacked_i18n::objnam::{self, ObjKind};
use nethacked_types::{Buc, ItemClass};

use super::show::invletter_value;
use crate::world::SimulationWorld;

/// What a menu goes by inside a class of objects (C `SORTLOOT_*`). Every
/// caller adds C's `SORTLOOT_PACK` as the option `sortpack` says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortLoot {
    /// Neither flag: by class, group and what the hero knows of the type with
    /// `sortpack`, else the order the objects lie in.
    Plain,
    /// `SORTLOOT_INVLET`: by inventory letter.
    Invlet,
    /// `SORTLOOT_LOOT`: by group, by how much the hero knows of the type, by
    /// name, then the better one first.
    Loot,
}

/// What `sortloot_cmp` compares after the names; the smaller comes first.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Quality {
    bucx: Reverse<u8>,
    greased: Reverse<bool>,
    erosion: u8,
    erodeproof: Reverse<bool>,
    spe: Reverse<i32>,
}

/// The class that C's `def_oc_syms` gives the symbol `sym`.
fn class_of_symbol(sym: char) -> Option<ItemClass> {
    use ItemClass::*;
    let all = [
        Illegal, Weapon, Armor, Ring, Amulet, Tool, Food, Potion, Scroll, Spellbook, Wand, Coin,
        Gem, Rock, Ball, Chain, Venom,
    ];
    all.into_iter().find(|class| class.symbol() == sym)
}

impl SimulationWorld {
    /// The order of `query_objlist`'s menus, by the option `sortloot`;
    /// `use_invlet` is its flag `USE_INVLET`.
    // C: part of `query_objlist` (pickup.c), container_contents (end.c)
    pub fn menu_sort(&self, use_invlet: bool) -> SortLoot {
        match self.options.sortloot {
            'f' => SortLoot::Loot,
            'l' if !use_invlet => SortLoot::Loot,
            _ if use_invlet => SortLoot::Invlet,
            _ => SortLoot::Plain,
        }
    }

    /// C `flags.inv_order`, the option `packorder`: the classes in the order
    /// of the pack. Venom is not in it.
    pub fn inv_order(&self) -> Vec<ItemClass> {
        let order = self.options.packorder.chars();
        order.filter_map(class_of_symbol).collect()
    }

    /// `INVORDER_SORT`: the objects of one class after another, in the order of
    /// the pack; those of a class keep their order.
    // C: part of `query_objlist` (pickup.c)
    pub fn group_by_class(&self, ids: &mut [ItemId]) {
        let order = self.inv_order();
        let place = |id: &ItemId| {
            let class = self.arena.items[*id].class;
            order
                .iter()
                .position(|c| *c == class)
                .unwrap_or(order.len())
        };
        ids.sort_by_key(place);
    }

    /// The objects `ids` in the order of a menu. Equal ones keep their order.
    /// Sorting two or more observes each, unless the hero is blind. Not
    /// modelled: `SORTLOOT_INUSE` (the agent's see-worn list).
    // C: invent.c sortloot, sortloot_cmp
    pub fn sortloot(&mut self, ids: &[ItemId], by: SortLoot) -> Vec<ItemId> {
        if ids.len() < 2 || (by == SortLoot::Plain && !self.options.sortpack) {
            return ids.to_vec();
        }
        ids.iter().for_each(|&id| self.loot_observe(id));
        if by == SortLoot::Loot {
            // the names it compares are xname's
            ids.iter().for_each(|&id| {
                self.cxname_view(id);
            });
        }
        self.loot_order(ids, by)
    }

    /// The order of [`Self::sortloot`] for the hero who looks at the objects;
    /// nothing is stored.
    // C: invent.c sortloot_cmp
    pub(crate) fn loot_order(&self, ids: &[ItemId], by: SortLoot) -> Vec<ItemId> {
        let mut sorted = ids.to_vec();
        let pack = self.options.sortpack;
        match by {
            SortLoot::Plain if pack => sorted.sort_by_key(|&id| self.loot_class(id)),
            SortLoot::Plain => {}
            SortLoot::Invlet => sorted.sort_by_key(|&id| {
                let class = self.loot_class(id).filter(|_| pack).map(|c| c.orderclass);
                (class, invletter_value(self.inv_letter(id)))
            }),
            SortLoot::Loot => sorted.sort_by_cached_key(|&id| {
                let class = self.loot_class(id);
                (class, self.loot_xname(id), self.loot_quality(id))
            }),
        }
        sorted
    }

    /// `loot_classify`'s first step: the hero who can see observes the
    /// object, as `xname` would, sooner.
    // C: invent.c loot_classify
    fn loot_observe(&mut self, id: ItemId) {
        if !self.blind() {
            self.observe_object(id);
        }
    }

    fn loot_class(&self, id: ItemId) -> Option<crate::discoveries::LootClass> {
        let dknown = self.arena.items.get(id).is_some_and(|i| i.obj.dknown);
        let seen = dknown || self.observes();
        let mut class = self.loot_classify(self.obj_idx(id)?, seen);
        if self.is_art(Some(id), "ART_SNICKERSNEE") {
            class.subclass = 6; // C is_pole
        }
        Some(class)
    }

    /// The name to sort by, without case: one of the stack, without what
    /// `xname` puts in front of it ("diluted", "holy", "moist", a glob's
    /// size) and without the name the hero gave it.
    // C: invent.c loot_xname
    fn loot_xname(&self, id: ItemId) -> String {
        let mut view = match self.otyp(id) {
            Some(K::CORPSE) => self.obj_view_unobserved(id),
            _ => self.obj_view(id),
        };
        let (spe, owt) = (view.spe, view.owt);
        let towel = self.otyp(id) == Some(K::TOWEL);
        let glob = view.typ.kind == ObjKind::Glob;
        view.diluted = false;
        if view.typ.kind == ObjKind::Water {
            view.buc = Buc::Uncursed;
        }
        if towel {
            view.spe = 0;
        }
        if glob {
            view.owt = 20; // a fresh glob: all have the same size in the name
        }
        if !view.artifact {
            view.oname = None;
        }
        let suffix = match () {
            () if towel && spe >= 3 => "x", // wet before moist before dry
            () if towel && spe > 0 => "y",
            () if towel => "z",
            () if !glob => "",
            () if owt <= 100 => "a",
            () if owt <= 300 => "b",
            () if owt <= 500 => "c",
            () => "d",
        };
        let name = objnam::cxname_singular(&view, self.locale);
        format!("{name}{suffix}").to_lowercase()
    }

    // C: invent.c sortloot_cmp
    fn loot_quality(&self, id: ItemId) -> Quality {
        let view = self.obj_view_unobserved(id);
        let bucx = match view.buc {
            _ if !view.bknown => 0,
            Buc::Cursed => 1,
            Buc::Uncursed => 2,
            Buc::Blessed => 3,
        };
        let shows_spe = view.typ.uses_known && view.typ.class != ItemClass::Food;
        let spe = match view.known {
            _ if !shows_spe => 0,
            true => view.spe,
            false => -1000,
        };
        Quality {
            bucx: Reverse(bucx),
            greased: Reverse(view.greased),
            erosion: self.greatest_erosion(id),
            erodeproof: Reverse(view.rknown && view.erodeproof),
            spe: Reverse(spe),
        }
    }
}
