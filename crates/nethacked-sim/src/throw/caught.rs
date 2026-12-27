//! What comes back to the hero's hand: C `AutoReturn` and
//! `return_throw_to_inv`.

use nethacked_arena::ItemId;
use nethacked_data::{ItemKindId as K, RoleId, WornMask};
use nethacked_i18n::Messages;

use super::Shot;
use crate::end::Killer;
use crate::events::GameEvent;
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

    /// A wielded missile returns to the hand it left (dothrow.c:1718-1727).
    pub(super) fn catch_missile(
        &mut self,
        obj: ItemId,
        twoweap: bool,
        events: &mut Vec<GameEvent>,
    ) {
        let obj = self.addinv(obj, events);
        self.encumber_msg(events);
        // addinv may have quivered it
        if self.uquiver() == Some(obj) {
            self.set_uquiver(None);
        }
        self.setuwep(Some(obj), events);
        self.set_twoweap(twoweap);
    }

    /// A returning missile not caught (dothrow.c:1730-1757).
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
        if self.plight.uswallow {
            self.swallowit(obj, shot, events);
            return;
        }
        if !self.ship_object(obj, self.hero_coord(), false, events) {
            self.dropy(obj, events);
        }
    }
}
