//! What comes back to the hero's hand: C `AutoReturn` and
//! `return_throw_to_inv`.

use nethacked_arena::ItemId;
use nethacked_data::{ItemKindId as K, RoleId, WornMask};
use nethacked_i18n::Messages;

use super::Shot;
use crate::end::Killer;
use crate::events::GameEvent;
use crate::trap::parts::Part;
use crate::world::{say, SimulationWorld};

impl SimulationWorld {
    /// C `AutoReturn(o, wmsk)`: the wielded aklys, a Valkyrie's wielded
    /// Mjollnir (whose strength the caller checks) and any boomerang.
    // C: dothrow.c AutoReturn
    pub(super) fn auto_return(&self, obj: ItemId, wmsk: WornMask) -> bool {
        let otyp = self.otyp(obj);
        let mjollnir = self.is_art(Some(obj), "ART_MJOLLNIR") && self.role_is(RoleId::Valkyrie);
        (wmsk.intersects(WornMask::W_WEP) && (otyp == Some(K::AKLYS) || mjollnir))
            || otyp == Some(K::BOOMERANG)
    }

    /// C `return_throw_to_inv`: the missile back in the pack, in the slot it
    /// left, or back in the stack it was split from. It merges with no other.
    // C: dothrow.c return_throw_to_inv
    pub(crate) fn return_throw_to_inv(
        &mut self,
        obj: ItemId,
        wep_mask: WornMask,
        twoweap: bool,
        shot: &Shot,
        events: &mut Vec<GameEvent>,
    ) {
        if self.undo_split(obj, shot, events) {
            self.encumber_msg(events);
            return;
        }
        let obj = self.addinv_in_place(obj, events);
        self.arena.items[obj].obj.nomerge = false;
        // in case addinv() autoquivered
        let wep = WornMask::W_WEP | WornMask::W_SWAPWEP;
        let quivered = self.uquiver() == Some(obj);
        if quivered && (self.owornmask(obj) | wep_mask).intersects(wep) {
            self.set_uquiver(None);
        }
        if wep_mask.intersects(WornMask::W_WEP) && self.uwep().is_none() {
            self.setuwep(Some(obj), events);
        } else if wep_mask.intersects(WornMask::W_SWAPWEP) && self.uswapwep().is_none() {
            self.set_uswapwep(Some(obj));
        } else if wep_mask.intersects(WornMask::W_QUIVER) && self.uquiver().is_none() {
            self.set_uquiver(Some(obj));
        }
        if twoweap && !self.worn().twoweap() {
            self.set_twoweap(true);
        }
        self.encumber_msg(events);
    }

    /// Undoes the volley's last split if `obj` is a half of it and the pack
    /// has the other, so that it cannot merge with some other stack. Whether it did.
    // C: dothrow.c return_throw_to_inv
    fn undo_split(&mut self, obj: ItemId, shot: &Shot, events: &mut Vec<GameEvent>) -> bool {
        let Some((child, parent)) = shot.split else {
            return false;
        };
        let other = if obj == child { parent } else { child };
        (obj == child || obj == parent)
            && self.invent().contains(&other)
            && self.unsplitobj(child, parent, events)
    }

    /// `throwit`'s Mjollnir or aklys on its way back: whether it is dealt with,
    /// or falls where it flew to.
    // C: dothrow.c throwit
    pub(super) fn missile_returns(
        &mut self,
        obj: ItemId,
        twoweap: bool,
        impaired: bool,
        shot: &mut Shot,
        events: &mut Vec<GameEvent>,
    ) -> bool {
        if self.rn2(100) != 0 {
            self.sho_obj_return_to_u(obj, shot, events);
            if !impaired && self.rn2(100) != 0 {
                self.says_returns(obj, true, events);
                let obj = self.back_in_pack(obj, events);
                self.setuwep(Some(obj), events);
                self.set_twoweap(twoweap);
            } else if shot.tethered {
                self.tethered_missed_catch(obj, events);
            } else {
                self.missed_catch(obj, shot, events);
            }
            return true;
        }
        if shot.tethered {
            self.tether_comes_off(shot, events);
        } else {
            self.says_returns(obj, false, events);
        }
        if self.plight.uswallow {
            self.swallowit(obj, shot, events);
            return true;
        }
        false
    }

    /// `throwit`: the missile returns to her hand (`caught`), or fails to.
    // C: dothrow.c throwit
    fn says_returns(&mut self, obj: ItemId, caught: bool, events: &mut Vec<GameEvent>) {
        let name = self.obj_name_observe(obj);
        let line = Messages::missile_returns(name.obj(), name.whose(), caught, self.locale);
        say(events, &line);
    }

    /// "The tether comes off your arm.", if the missile had one.
    // C: dothrow.c throwit
    pub(super) fn tether_comes_off(&self, shot: &Shot, events: &mut Vec<GameEvent>) {
        if shot.tethered {
            let arm = self.body_part(self.player_id, Part::Arm);
            say(events, &Messages::tether_comes_off(None, arm, self.locale));
        }
    }

    /// A returning missile is in the pack again, and not in the quiver, where
    /// `addinv` may have put it.
    // C: part of dothrow.c throwit
    fn back_in_pack(&mut self, obj: ItemId, events: &mut Vec<GameEvent>) -> ItemId {
        let obj = self.addinv(obj, events);
        self.encumber_msg(events);
        if self.uquiver() == Some(obj) {
            self.set_uquiver(None);
        }
        obj
    }

    /// A tethered missile not caught: it is in the pack again, and its tether
    /// off her arm, which it may have hit.
    // C: part of dothrow.c throwit
    fn tethered_missed_catch(&mut self, obj: ItemId, events: &mut Vec<GameEvent>) {
        let hits = self.rn2(2) != 0;
        let obj = self.back_in_pack(obj, events);
        let arm = self.body_part(self.player_id, Part::Arm);
        let name = self.simpleonames(obj);
        let dmg = if hits { 1 + self.rnd(3) as i32 } else { 0 };
        let line = Messages::tethered_missed_catch(&name, arm, hits, self.locale);
        say(events, &line);
        if hits {
            self.missile_hits_arm(obj, dmg, events);
            if self.ending.game.is_none() {
                let line = Messages::tether_comes_off(Some(&name), arm, self.locale);
                say(events, &line);
            }
        }
    }

    /// The damage of a returning missile that hits her arm.
    // C: part of dothrow.c throwit
    fn missile_hits_arm(&mut self, obj: ItemId, mut dmg: i32, events: &mut Vec<GameEvent>) {
        if self.oartifact(obj).is_some() {
            self.artifact_hit(None, self.player_id, obj, &mut dmg, 0, events);
        }
        if self.half_physical_damage() {
            dmg = (dmg + 1) / 2;
        }
        // C killer_xname(obj), KILLED_BY (dothrow.c:1747): "an aklys"
        let killer = self.killer_xname_observe(obj);
        self.losehp(dmg, Killer::by(killer), events);
    }

    /// A returning missile without a tether not caught (dothrow.c:1730-1757).
    pub(super) fn missed_catch(
        &mut self,
        obj: ItemId,
        shot: &mut Shot,
        events: &mut Vec<GameEvent>,
    ) {
        let mut dmg = self.rn2(2) as i32;
        // Tobjnam names it, except for "Something" when blind and no damage
        // (dothrow.c:1733-1742)
        if !(self.blind() && dmg == 0) {
            self.observe_for_name(obj);
        }
        let hits = dmg != 0;
        if hits {
            dmg += self.rnd(3) as i32;
        }
        let (name, lev) = (self.obj_name(obj), self.levitation());
        let line = Messages::missed_catch(name.obj(), name.whose(), hits, lev, self.locale);
        say(events, &line);
        if hits {
            self.missile_hits_arm(obj, dmg, events);
        }
        if self.plight.uswallow {
            self.swallowit(obj, shot, events);
            return;
        }
        if !self.ship_object(obj, self.hero_coord(), false, events) {
            self.dropy(obj, events);
        }
    }
}
