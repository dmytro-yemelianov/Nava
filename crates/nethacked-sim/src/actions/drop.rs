//! Dropping (C `do.c`): `d`, with and without a count, and what puts an
//! object on the floor at the hero's feet (`dropx`, `dropy`, `dropz`).

use nethacked_arena::{ActorId, HowLost, ItemId};
use nethacked_core::energy::NORMAL_SPEED;
use nethacked_data::mondata::digests;
use nethacked_data::props::intrinsic::{I_SPECIAL, TIMEOUT};
use nethacked_data::{Prop, WornMask};
use nethacked_i18n::{Inside, Messages};
use nethacked_types::Tile;

use crate::events::GameEvent;
use crate::question::{PendingQuestion, Then};
use crate::trap::parts::Part;
use crate::world::{say, SimulationWorld};

impl SimulationWorld {
    /// `d`: drops the object at `idx` of the pack, or `count` of it: getobj
    /// splits that many off the stack first. A count of 0 cancels.
    // C: do.c dodrop
    pub(crate) fn dodrop(&mut self, idx: usize, count: Option<u32>) -> Vec<GameEvent> {
        let mut events = Vec::new();
        let Some(obj) = self.carried_at(idx) else {
            say(&mut events, "You don't have that item in your pack.");
            return events;
        };
        let dropped = self.dropping_to_sell(|w| w.menudrop_split(obj, count, &mut events));
        if dropped {
            self.scheduler.hero_act(NORMAL_SPEED);
        }
        events
    }

    /// `dodrop`'s frame round getobj and drop: in a shop the hero offers
    /// what she drops for sale. C's result is never `ECMD_OK`, so what she had
    /// begun is over even when nothing is dropped (`ECMD_FAIL`).
    // C: do.c dodrop
    pub(super) fn dropping_to_sell(&mut self, drop: impl FnOnce(&mut Self) -> bool) -> bool {
        if self.hero_rooms.ushops[0] != 0 {
            self.sellobj_state(crate::shk::SELL_DELIBERATE);
        }
        let result = drop(self);
        if self.hero_rooms.ushops[0] != 0 {
            self.sellobj_state(crate::shk::SELL_NORMAL);
        }
        if !result && self.pending.is_none() {
            self.command_failed();
        }
        self.reset_occupations();
        result
    }

    /// `d$`: drops the gold of the purse, or `count` of it; whether time
    /// passes.
    // C: do.c dodrop
    pub(crate) fn drop_gold(&mut self, count: Option<u32>, events: &mut Vec<GameEvent>) -> bool {
        self.dropping_to_sell(|w| match w.getobj_gold(count) {
            Some(gold) => w.drop(gold, events),
            None => false,
        })
    }

    /// Drops `count` of `obj`, or all of it. A stack that does not split stays whole, and a
    /// cursed loadstone's refusal speaks of the count.
    // C: do.c menudrop_split, invent.c getobj (split_otmp)
    pub(super) fn menudrop_split(
        &mut self,
        obj: ItemId,
        count: Option<u32>,
        events: &mut Vec<GameEvent>,
    ) -> bool {
        let part = count.is_some_and(|n| n < self.arena.items[obj].quantity);
        let Some((obj, _)) = self.getobj_split(obj, count) else {
            return false;
        };
        self.canletgo_part(obj, "drop", part, events) && self.drop_checked(obj, events)
    }

    /// Drops `obj` out of the pack; whether time passes.
    // C: do.c drop
    pub(super) fn drop(&mut self, obj: ItemId, events: &mut Vec<GameEvent>) -> bool {
        // something worn or a welded weapon stays, with no time (ECMD_FAIL)
        self.canletgo(obj, "drop", events) && self.drop_checked(obj, events)
    }

    /// `drop` of what she can let go: a corpse that would petrify her is asked about first.
    // C: do.c drop
    fn drop_checked(&mut self, obj: ItemId, events: &mut Vec<GameEvent>) -> bool {
        !self.better_not_try_to_drop_that(obj) && self.drop_on(obj, events)
    }

    /// Whether the drop of `obj` waits for the word "yes": a corpse that would petrify the
    /// bare hands that hold it.
    // C: do.c better_not_try_to_drop_that
    fn better_not_try_to_drop_that(&mut self, obj: ItemId) -> bool {
        if self.u_safe_from_fatal_corpse(obj) {
            return false;
        }
        let hand = self.body_part(self.player_id, Part::Hand);
        let query = Messages::drop_unprotected(&self.obj_pmname_of(obj), hand, self.locale);
        self.paranoid_ynq(true, &query, false, Then::DropCorpse { obj, drops: None });
        true
    }

    /// The rest of `drop`, once nothing holds it back.
    // C: do.c drop
    pub(super) fn drop_on(&mut self, obj: ItemId, events: &mut Vec<GameEvent>) -> bool {
        if Some(obj) == self.uwep() && self.welded_learn(Some(obj)) {
            self.weldmsg(Some(obj), events);
            return false;
        }
        self.leave_slots(obj, events);
        if let Some(mon) = self.engulfer() {
            // barrier between you and the floor
            if self.options.verbose {
                self.say_drop_into(mon, obj, events);
            }
        } else {
            if self.goes_down_sink(obj) {
                self.dosinkring(obj, events);
                return true;
            }
            if !self.can_reach_floor(true) {
                self.drop_from_above(obj, events);
                return true;
            }
            if !self.on_altar() {
                self.say_drop(obj, events);
            }
        }
        self.arena.items[obj].obj.how_lost = HowLost::Dropped;
        self.dropx(obj, events);
        true
    }

    /// `drop` of a hero who cannot reach the floor. If she levitates by the
    /// artifact's own power, it hits the floor before she comes down.
    // C: do.c drop
    fn drop_from_above(&mut self, obj: ItemId, events: &mut Vec<GameEvent>) {
        let (art, arti) = (WornMask::W_ART.bits(), WornMask::W_ARTI.bits());
        let levhack = self.finesse_ahriman(obj);
        if levhack {
            self.hero_props.get_mut(Prop::Levitation).extrinsic = art; // other than W_ARTI
        }
        self.say_drop(obj, events);
        self.freeinv(obj, events);
        self.hitfloor(obj, true, events);
        if levhack {
            self.float_down(I_SPECIAL | TIMEOUT, arti | art, events);
        }
    }

    /// "You drop <doname>.", which observes the object.
    fn say_drop(&mut self, obj: ItemId, events: &mut Vec<GameEvent>) {
        if !self.options.verbose {
            return;
        }
        let name = self.doname_observe(obj);
        say(events, &Messages::you_drop(&name, self.locale));
    }

    /// "You drop <doname> into <the engulfer>.": an unpaid object is named by
    /// `yobjnam`, and a digesting engulfer by its stomach.
    // C: do.c drop
    fn say_drop_into(&mut self, mon: ActorId, obj: ItemId, events: &mut Vec<GameEvent>) {
        let into = match self.mdat(mon).is_some_and(digests) {
            true => self.engulfer_stomach_name(mon),
            false => self.engulfer_inside(mon, Inside::Bare),
        };
        let onam = match self.is_unpaid(obj) {
            true => self.yobjnam_observe(obj, None),
            false => self.doname_observe(obj),
        };
        say(events, &Messages::drop_into(&onam, &into, self.locale));
    }

    /// C `IS_ALTAR` of the hero's square.
    pub(crate) fn on_altar(&self) -> bool {
        let tile = self.level.get_tile(self.hero_coord());
        matches!(tile, Tile::Altar { .. })
    }

    /// `drop`'s and `dropz`'s `setuwep`, `setuqwep` and `setuswapwep`.
    pub(crate) fn leave_slots(&mut self, obj: ItemId, events: &mut Vec<GameEvent>) {
        if Some(obj) == self.uwep() {
            self.setuwep(None, events);
        }
        if Some(obj) == self.uquiver() {
            self.set_uquiver(None);
        }
        if Some(obj) == self.uswapwep() {
            self.set_uswapwep(None);
        }
    }

    /// Takes a dropped object out of the inventory and onto the floor.
    // C: do.c dropx
    pub(crate) fn dropx(&mut self, obj: ItemId, events: &mut Vec<GameEvent>) {
        self.freeinv(obj, events);
        if !self.plight.uswallow {
            if self.ship_object(obj, self.hero_coord(), false, events) {
                return;
            }
            if self.on_altar() {
                self.doaltarobj(obj, events); // set bknown
            }
        }
        self.dropy(obj, events);
    }

    /// Puts an object no one holds on the floor at the hero's feet, where it
    /// joins a stack, or into the engulfer she is inside.
    // C: do.c dropy
    pub(crate) fn dropy(&mut self, obj: ItemId, events: &mut Vec<GameEvent>) {
        self.dropz(obj, false, events);
    }

    /// `dropy`, with what an impact does to a box's contents.
    // C: do.c dropz
    pub(crate) fn dropz(&mut self, obj: ItemId, with_impact: bool, events: &mut Vec<GameEvent>) {
        self.leave_slots(obj, events);
        if let Some(mon) = self.engulfer() {
            self.dropz_inside(mon, obj, events);
        } else {
            let here = self.hero_coord();
            if self.flooreffects(obj, here, "drop", events) {
                return;
            }
            self.place_object_with(obj, here, events);
            if with_impact {
                self.container_impact_dmg(obj, here, events);
            }
            self.impact_disturbs_zombies(obj, with_impact);
            if self.worn.uball == Some(obj) {
                self.drop_ball(here, (0, 0), events);
            } else if self.level.flags.has_shop {
                self.sellobj(obj, here, events);
            }
            events.push(GameEvent::ItemDropped {
                actor: self.player_id,
                item: obj,
            });
            if matches!(self.pending, Some(PendingQuestion::Sell(_))) {
                return; // C is in `sellobj`: the answer does what is left
            }
            self.stackobj(obj, events);
        }
        self.encumber_msg(events);
    }
}
