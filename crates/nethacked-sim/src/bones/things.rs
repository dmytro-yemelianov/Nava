//! What becomes of the objects of a level that turns into bones: the hero's own, and what
//! each one must not take into the next game.

use nethacked_arena::{ActorId, ItemId, ItemLocation};
use nethacked_data::mondata::{
    is_undead, likes_gems, likes_gold, likes_magic, likes_objs, unique_corpstat,
};
use nethacked_data::{ItemKindId as K, MonsterSpeciesId as M};
use nethacked_dungeon::room::{rtype::SHOPBASE, NO_ROOM, ROOMOFFSET};
use nethacked_types::artiexist::ONAME_BONES;
use nethacked_types::{Coord, ItemClass};

use crate::events::GameEvent;
use crate::fruit::sanitize_name;
use crate::monmove::isok;
use crate::world::SimulationWorld;

impl SimulationWorld {
    /// C `goodfruit(id)`: a fruit of this kind is on the level, so the kind goes with it.
    // C: bones.c goodfruit
    fn goodfruit(&mut self, id: i8) {
        let list = &mut self.progress.history.fruits.list;
        if let Some(f) = list.iter_mut().find(|f| f.fid == -id) {
            f.fid = id;
        }
    }

    /// C `set_ghostly_objlist(objchain)`.
    // C: bones.c set_ghostly_objlist
    pub(super) fn set_ghostly_objlist(&mut self, chain: &[ItemId]) {
        for &obj in chain {
            self.arena.items[obj].obj.ghostly = true;
        }
    }

    /// The gold is an object of the pack again, as in C: the first of it.
    pub(super) fn purse_to_pack(&mut self) {
        if self.player_gold == 0 {
            return;
        }
        let gold = self.purse_coins(self.player_gold);
        let hers = ItemLocation::CarriedBy(self.player_id);
        self.arena.set_location(gold, hers);
    }

    /// C `resetobjs(ochain, FALSE)`: each object of the chain, and what is in it, loses
    /// what this hero knows of it and what the next game must not get.
    // C: bones.c resetobjs
    pub(super) fn resetobjs_saving(&mut self, chain: &[ItemId]) {
        for &otmp in chain {
            let contents = self.arena.items_in_container(otmp);
            self.resetobjs_saving(&contents);
            if self.arena.items[otmp].obj.in_use {
                // a bag of holding that was blowing up takes what it still
                // holds with it
                self.delete_contents(otmp);
                self.obj_extract_self(otmp);
                self.dealloc_obj(otmp);
                continue;
            }
            self.forget_object(otmp);
            self.strip_name(otmp);
            self.reset_kind(otmp);
        }
    }

    /// C `resetobjs(ochain, TRUE)`: each object of the chain, and what is in it, is one of
    /// this game's: no artifact comes twice, and food she cannot have bitten is not for sale.
    // C: bones.c resetobjs
    pub(super) fn resetobjs_restoring(&mut self, chain: &[ItemId]) {
        for &otmp in chain {
            let contents = self.arena.items_in_container(otmp);
            self.resetobjs_restoring(&contents);
            if self.arena.items[otmp].obj.in_use {
                // a bag of holding that was blowing up takes what it still
                // holds with it
                self.delete_contents(otmp);
                self.obj_extract_self(otmp);
                self.dealloc_obj(otmp);
                continue;
            }
            if let Some(art) = self.arena.items[otmp].artifact_id.clone() {
                self.artifact_of_bones(otmp, &art);
            } else {
                let oname = &mut self.arena.items[otmp].obj.oname;
                *oname = oname.as_deref().map(sanitize_name);
            }
            let item = &self.arena.items[otmp];
            if item.class == ItemClass::Food && item.obj.oeaten != 0 {
                self.arena.items[otmp].obj.no_charge = self.lies_in_tended_shop(otmp);
            }
        }
    }

    /// An artifact this game has already, or her own quest's, is a plain object.
    // C: part of `resetobjs` (bones.c)
    fn artifact_of_bones(&mut self, otmp: ItemId, art: &str) {
        if self.arena.artiexist.contains(art) || self.is_quest_artifact(otmp) {
            let item = &mut self.arena.items[otmp];
            item.artifact_id = None;
            item.obj.free_oname();
            return;
        }
        self.arena.items[otmp].obj.age = 0;
        if self.otyp(otmp) == Some(K::RIN_INCREASE_DAMAGE) {
            self.arena.items[otmp].enchantment = 0;
        }
        self.arena.artiexist.origin(art, ONAME_BONES);
    }

    /// It, or what it is in, lies in a shop whose keeper is there.
    // C: part of `resetobjs` (bones.c)
    fn lies_in_tended_shop(&self, otmp: ItemId) -> bool {
        let mut top = otmp;
        while let ItemLocation::InContainer(outer) = self.arena.items[top].location {
            top = outer;
        }
        let ItemLocation::Floor(at) = self.arena.items[top].location else {
            return false;
        };
        // can't use costly_spot() since its result depends upon hero's location
        let shop = self.in_rooms(at, SHOPBASE).first().copied();
        self.inside_shop(at) != NO_ROOM
            && shop.is_some_and(|p| self.tended_shop(usize::from(p - ROOMOFFSET)))
    }

    /// `resetobjs` while saving: what is known of the object, and whose it was.
    // C: bones.c resetobjs
    fn forget_object(&mut self, otmp: ItemId) {
        let uses_known = self.uses_known(otmp);
        let item = &mut self.arena.items[otmp];
        item.trap_known = false;
        let obj = &mut item.obj;
        obj.known &= !uses_known;
        (obj.dknown, obj.bknown, obj.rknown) = (false, false, false);
        (obj.lknown, obj.cknown) = (false, false);
        obj.invlet = '\0';
        obj.no_charge = false;
        obj.how_lost = nethacked_arena::HowLost::None;
    }

    /// `resetobjs` while saving: a name the hero gave goes; those of statues, novels and
    /// the corpses of special monsters stay.
    // C: bones.c resetobjs
    fn strip_name(&mut self, otmp: ItemId) {
        let special = |m| m >= usize::from(M::LONG_WORM_TAIL.0); // SPECIAL_PM
        let stays = match self.otyp(otmp) {
            Some(K::STATUE | K::SPE_NOVEL) => true,
            Some(K::CORPSE) => self.corpsenm(otmp).is_some_and(special),
            _ => self.arena.items[otmp].artifact_id.is_some(),
        };
        if !stays {
            self.arena.items[otmp].obj.free_oname();
        }
    }

    /// `resetobjs` while saving, by the kind of the object.
    // C: bones.c resetobjs
    fn reset_kind(&mut self, otmp: ItemId) {
        let spe = self.arena.items[otmp].enchantment;
        match self.otyp(otmp) {
            Some(K::SLIME_MOLD) => self.goodfruit(spe),
            // 0: delivered in-game via external event; 1: from bones or wishing
            Some(K::SCR_MAIL) if spe == 0 => self.arena.items[otmp].enchantment = 1,
            Some(K::SCR_MAIL) => {}
            // not "laid by you" in next game
            Some(K::EGG) => self.arena.items[otmp].enchantment = 0,
            Some(K::TIN) => {
                // make tins of unique monster's meat be empty
                let of = self.corpsenm(otmp).map(|m| &self.ruleset.monsters[m]);
                if of.is_some_and(unique_corpstat) {
                    self.put_corpsenm(otmp, None);
                }
            }
            Some(K::CORPSE | K::STATUE) => self.forget_incarnation(otmp),
            _ if self.is_achievement_prize(otmp) => self.arena.items[otmp].obj.nomerge = false,
            Some(K::AMULET_OF_YENDOR) => self.cursed_as(otmp, K::FAKE_AMULET_OF_YENDOR),
            Some(K::CANDELABRUM_OF_INVOCATION) => self.candles_of(otmp, spe),
            Some(K::BELL_OF_OPENING) => {
                let owt = self.arena.items[otmp].weight; // C does not weigh it again
                self.cursed_as(otmp, K::BELL);
                self.arena.items[otmp].weight = owt;
            }
            Some(K::SPE_BOOK_OF_THE_DEAD) => self.cursed_as(otmp, K::SPE_BLANK_PAPER),
            _ => {}
        }
    }

    /// The object is of the kind `otyp` now, and cursed.
    fn cursed_as(&mut self, otmp: ItemId, otyp: K) {
        self.set_otyp(otmp, otyp);
        self.curse(otmp);
    }

    /// The Candelabrum, with `spe` candles in it, is those candles, or one.
    // C: part of `resetobjs` (bones.c)
    fn candles_of(&mut self, otmp: ItemId, spe: i8) {
        if self.arena.items[otmp].obj.lamplit {
            self.end_burn(otmp, true);
        }
        self.set_otyp(otmp, K::WAX_CANDLE);
        let item = &mut self.arena.items[otmp];
        item.obj.age = 50; // assume used
        if spe > 0 {
            item.quantity = spe as u32;
        }
        item.enchantment = 0;
        self.set_own_weight(otmp);
        self.curse(otmp);
    }

    /// The body or statue of a unique monster, a shopkeeper, a priest or a guard does not
    /// come back as itself.
    // C: part of `resetobjs` (bones.c)
    fn forget_incarnation(&mut self, otmp: ItemId) {
        let item = &self.arena.items[otmp];
        let has_omonst = item.saved_monster_traits.is_some() || item.obj.omonst.is_some();
        let own = self.corpsenm(otmp).filter(|_| has_omonst);
        let Some(mnum) = own.and_then(|m| self.cant_revive(m, false, None)) else {
            return;
        };
        let item = &mut self.arena.items[otmp];
        (item.saved_monster_traits, item.obj.omonst) = (None, None);
        // otherwise eating this corpse would behave as if it remains unique
        let doppelganger = self.species_index(M::DOPPELGANGER) == Some(mnum);
        if doppelganger && self.otyp(otmp) == Some(K::CORPSE) {
            self.set_corpsenm(otmp, Some(mnum), self.birthplace());
        }
    }

    /// C `give_to_nearby_mon(otmp, x, y)`: to a monster next to `at` that likes things, or
    /// to the floor.
    // C: bones.c give_to_nearby_mon
    fn give_to_nearby_mon(&mut self, otmp: ItemId, at: Coord, events: &mut Vec<GameEvent>) {
        let mut selected = None;
        let mut nmon = 0;
        for xx in at.x as i32 - 1..=at.x as i32 + 1 {
            for yy in at.y as i32 - 1..=at.y as i32 + 1 {
                let there = isok(xx, yy).filter(|&c| c != self.hero_coord());
                let Some(mon) = there.and_then(|c| self.m_at(c)) else {
                    continue;
                };
                let likes = |d| likes_gold(d) || likes_gems(d) || likes_objs(d) || likes_magic(d);
                if !self.mdat(mon).is_some_and(likes) {
                    continue;
                }
                nmon += 1;
                if self.rn2(nmon) == 0 {
                    selected = Some(mon);
                }
            }
        }
        match selected {
            Some(mon) if self.can_carry(mon, otmp) != 0 => {
                self.add_to_minv(mon, otmp, events);
            }
            _ => self.place_object_with(otmp, at, events),
        }
    }

    /// C `drop_upon_death(mtmp, cont, x, y)`: all she carries goes to `mon`, whom she rises
    /// as, into `cont`, her statue, or to the floor at `at`; four in five things are cursed.
    // C: bones.c drop_upon_death
    pub(crate) fn drop_upon_death(
        &mut self,
        mon: Option<ActorId>,
        cont: Option<ItemId>,
        at: Coord,
    ) {
        let events = &mut Vec::new(); // no line: nobody is left to read it
        self.worn.twoweap = false; // bypass set_twoweap()
        self.purse_to_pack();
        let undead = mon.is_none_or(|m| self.mdat(m).is_some_and(is_undead));
        for otmp in self.invent() {
            // lamps don't go out when dropped; asked while it is worn, for the dragon scales
            let smothered = cont.is_some() || self.artifact_light(otmp);
            if smothered && self.obj_is_burning(otmp) {
                self.end_burn(otmp, true);
            }
            self.worn.forget(otmp);
            self.obj_extract_self(otmp);
            // when turning into green slime, all gear remains held
            if undead {
                self.obj_no_longer_held(otmp, events);
            }
            self.arena.items[otmp].obj.owornmask = 0;
            if self.otyp(otmp) == Some(K::SLIME_MOLD) {
                self.goodfruit(self.arena.items[otmp].enchantment);
            }
            if self.rn2(5) != 0 {
                self.curse(otmp);
            }
            if let Some(mon) = mon {
                self.add_to_minv(mon, otmp, events);
            } else if let Some(cont) = cont {
                self.add_to_container(cont, otmp);
            } else if self.rn2(8) == 0 {
                self.give_to_nearby_mon(otmp, at, events);
            } else {
                self.place_object_with(otmp, at, events);
            }
        }
        if let Some(cont) = cont {
            self.container_weight(cont);
        }
    }
}
