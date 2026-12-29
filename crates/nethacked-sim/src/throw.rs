//! Throwing and firing (C `dothrow.c`): `t` and `f`, the volley, the
//! missile's flight and landing, hitting a monster, breaking.

mod assist;
mod boomerang;
mod breaks;
mod caught;
pub(crate) mod drawn;
pub(crate) mod flight;
mod gold;
mod hurtle;
mod kicked;
mod leader;
mod liquid;
mod mhurtle;
mod range;
mod skip;
mod thit;
mod unicorn;
mod up;
mod volley;

pub(crate) use flight::{closed_door, isok, throwing_weapon, zap_pos};
pub(crate) use mhurtle::Flight;
pub(crate) use thit::msize;
pub(crate) use volley::multishot_class_bonus;

use nethacked_arena::ItemId;
use nethacked_core::energy::NORMAL_SPEED;
use nethacked_data::mondata::{nohands, notake};
use nethacked_data::{ItemKindId as K, WornMask};
use nethacked_i18n::Messages;
use nethacked_types::{Buc, Coord, Direction, SlotId};

use crate::events::GameEvent;
use crate::weapon::is_ammo;
use crate::world::{say, SimulationWorld};

/// C's state of one throw: `gm.m_shot`, the direction `u.dx/dy/dz`,
/// `gb.bhitpos`, `gt.thrownobj` and `iflags.returning_missile`.
#[derive(Debug, Clone)]
pub(crate) struct Shot {
    /// C `m_shot.n`, `m_shot.i`: the volley's size and this missile.
    pub(crate) n: u32,
    pub(crate) i: u32,
    /// C `m_shot.o`: the volley's object type.
    pub(crate) o: Option<K>,
    /// C `m_shot.s`: shot from a launcher.
    pub(crate) s: bool,
    pub(crate) dx: isize,
    pub(crate) dy: isize,
    pub(crate) dz: i32,
    pub(crate) bhitpos: Coord,
    /// C `gt.thrownobj`.
    pub(crate) thrown: Option<ItemId>,
    /// C `HMON_KICKED`: kicked, not thrown.
    pub(crate) kicked: bool,
    /// C `iflags.returning_missile`.
    pub(crate) returning: bool,
    /// C `tethered_weapon`: a wielded aklys, whose tether has not come off.
    pub(crate) tethered: bool,
    /// C `context.objsplit`: the last part split off and its stack.
    pub(crate) split: Option<(ItemId, ItemId)>,
}

impl Shot {
    pub(crate) fn new(dir: Direction, at: Coord) -> Self {
        let (dx, dy) = dir.delta();
        let dz = match dir {
            Direction::Up => -1,
            Direction::Down => 1,
            _ => 0,
        };
        Shot {
            n: 0,
            i: 0,
            o: None,
            s: false,
            dx,
            dy,
            dz,
            bhitpos: at,
            thrown: None,
            kicked: false,
            returning: false,
            tethered: false,
            split: None,
        }
    }

    /// C `throwit_return(clear_thrownobj)`: the missile no longer returns,
    /// and with `clear` no throw is in flight.
    // C: dothrow.c throwit_return
    pub(crate) fn throwit_return(&mut self, clear: bool) {
        self.returning = false;
        if clear {
            self.thrown = None;
        }
    }

    /// C `mshot_xname`'s ordinal: `Some(i)` within a volley of this type.
    pub(crate) fn ordinal(&self, otyp: Option<K>) -> Option<u32> {
        (self.n > 1 && self.o == otyp).then_some(self.i)
    }
}

impl SimulationWorld {
    /// `t`: throw the carried item at `item` toward `dir`, at most
    /// `shotlimit` of a volley (C's count prefix). `count` is the count
    /// typed at getobj's prompt: getobj splits that many off the stack and
    /// `throw_obj` throws the part; a cancelled or refused throw puts what
    /// is left of it back (`unsplit_stack`). A2 asks getobj's question and
    /// its one-at-a-time rule (invent.c:2028-2047).
    // C: dothrow.c dothrow
    pub(crate) fn throw(
        &mut self,
        item: usize,
        count: Option<u32>,
        shotlimit: Option<u32>,
        dir: Option<Direction>,
    ) -> Vec<GameEvent> {
        let mut events = Vec::new();
        if !self.ok_to_throw(&mut events) {
            return events;
        }
        let Some(obj) = self.carried_at(item) else {
            say(&mut events, Messages::no_such_object(self.locale));
            return events;
        };
        let Some((obj, split)) = self.getobj_split(obj, count) else {
            return events;
        };
        if self.throw_obj(obj, shotlimit.unwrap_or(0), dir, split, &mut events) {
            self.scheduler.hero_act(NORMAL_SPEED);
        }
        events
    }

    /// getobj's split of a counted pick (invent.c:2075-2084): the object
    /// handed on and the split (the part, its stack). `None`: a count of 0,
    /// getobj's cancel. A count of the whole stack splits nothing, nor
    /// does an unsplittable stack; [`Self::canletgo_part`] is told of the
    /// count of a cursed loadstone (C's `corpsenm` kludge).
    // The interface asks getobj's prompt with its lists, and the command says the refusal of
    // what it would not take (`silly_thing`).
    // C: invent.c getobj (split_otmp)
    pub(crate) fn getobj_split(
        &mut self,
        obj: ItemId,
        count: Option<u32>,
    ) -> Option<(ItemId, Option<(ItemId, ItemId)>)> {
        let quan = self.arena.items.get(obj).map_or(0, |i| i.quantity);
        match count {
            Some(0) => None,
            Some(cnt) if cnt < quan && self.splittable(obj) => {
                let part = self.splitobj(obj, cnt);
                Some((part, Some((part, obj))))
            }
            _ => Some((obj, None)),
        }
    }

    /// C `splittable`: not a cursed loadstone, nor the welded weapon, whose
    /// curse the hero learns of by this.
    // C: invent.c splittable
    pub fn splittable(&mut self, obj: ItemId) -> bool {
        let cursed = self
            .arena
            .items
            .get(obj)
            .is_some_and(|i| i.buc == Buc::Cursed);
        let loadstone = self.weapon_obj(obj).and_then(|o| o.otyp) == Some(K::LOADSTONE);
        let welded = Some(obj) == self.uwep() && self.welded_learn(self.uwep());
        !((loadstone && cursed) || welded)
    }

    /// `f`: fire the quivered item toward `dir`, or the wielded aklys. With the
    /// option `autoquiver` an empty quiver is filled first. When fire-assist has a
    /// plan (see [`Self::fireassist`]) `f` queues it and takes no time itself. C's
    /// `doquiver_core("fire")` when the quiver stays empty is [`Self::fire_refill`]
    /// (A2 asks its question).
    // C: dothrow.c dofire
    pub(crate) fn fire(&mut self, dir: Direction) -> Vec<GameEvent> {
        let mut events = Vec::new();
        if !self.ok_to_throw(&mut events) {
            return events;
        }
        if self.fire_applied(&mut events) {
            return events;
        }
        let thrown_as_is = self.wielded_returns();
        if !thrown_as_is && self.uquiver().is_none() {
            if self.options.autoquiver {
                self.autoquiver(&mut events);
                // with ammunition quivered the polearm may be the thing to use
                if self.fire_applied(&mut events) {
                    return events;
                }
            } else if self.fireassist(dir).is_none() {
                say(&mut events, Messages::have_no_ammunition(self.locale));
            }
        }
        if !thrown_as_is && self.queue_fireassist(dir) {
            return events;
        }
        let obj = match thrown_as_is {
            true => self.uwep(),
            false => self.uquiver(),
        };
        if obj.is_some_and(|obj| self.throw_obj(obj, 0, Some(dir), None, &mut events)) {
            self.scheduler.hero_act(NORMAL_SPEED);
        }
        events
    }

    /// `f` throws the wielded aklys, boomerang or Mjollnir, which comes back, and fire-assist
    /// is skipped: nothing else but ammunition is quivered.
    // C: part of dothrow.c dofire
    pub(crate) fn wielded_returns(&self) -> bool {
        let returns = self.uwep().is_some_and(|w| self.throw_and_return(w));
        let quiver = self.uquiver().and_then(|q| self.weapon_obj(q));
        returns && quiver.is_none_or(|o| is_ammo(o.class, o.skill))
    }

    /// `f` applies the polearm or the whip in her hands ([`Self::fire_applies`]), and does no
    /// more.
    // C: part of dothrow.c dofire
    fn fire_applied(&mut self, events: &mut Vec<GameEvent>) -> bool {
        let Some(uwep) = self.fire_applies() else {
            return false;
        };
        let took = match self.otyp(uwep) {
            Some(K::BULLWHIP) => self.use_whip(uwep, events),
            _ => self.use_pole(uwep, true, events),
        };
        if took {
            self.scheduler.hero_act(NORMAL_SPEED);
        }
        true
    }

    /// `f` with nothing quivered, from C `dofire`'s refill on:
    /// `doquiver_core("fire")` readies `count` of the carried `item` (0:
    /// the whole stack) with C's "You ready:" line; then the polearm in her hands
    /// strikes who it reaches, and that is all; else fire-assist, when
    /// it has a plan, ends this `f` (A2 sends its steps), else `throw_obj`
    /// throws the quiver toward `dir` (`None`: the direction was
    /// cancelled). One command, so it takes one move when either part
    /// takes time (dothrow.c:582-585). A2 sends it only when `dofire`
    /// reaches the refill: no wielded aklys, polearm or bullwhip, and no
    /// polearm to swap to.
    // C: dothrow.c dofire
    pub(crate) fn fire_refill(
        &mut self,
        item: SlotId,
        count: u32,
        shotlimit: Option<u32>,
        dir: Option<Direction>,
    ) -> Vec<GameEvent> {
        let mut events = Vec::new();
        if !self.ok_to_throw(&mut events) {
            return events;
        }
        let pick = self.fire_pick(item, count);
        let res = self.doquiver_core("fire", pick, &mut events);
        // C returns what use_pole does: the time of the refill is not counted
        if self.uquiver().is_some() && self.fire_applied(&mut events) {
            return events;
        }
        // C obj = uquiver: nothing readied ends `f`, and so does a plan of
        // fire-assist's (it queues its steps and returns res)
        let readied = self.uquiver();
        let altres = match readied {
            Some(obj) if self.fireassist(Direction::None).is_none() => {
                self.throw_obj(obj, shotlimit.unwrap_or(0), dir, None, &mut events)
            }
            _ => false,
        };
        if res {
            self.moveloop.failed = false; // C returns `res`, whatever became of the throw
        } else if readied.is_none() {
            self.command_failed(); // C: altres = ECMD_CANCEL
        }
        if res || altres {
            self.scheduler.hero_act(NORMAL_SPEED);
        }
        events
    }

    /// Whether her form and her load let her throw or shoot at all; the
    /// count prefix's `multi` is the agent's.
    // C: dothrow.c ok_to_throw
    pub(crate) fn ok_to_throw(&mut self, events: &mut Vec<GameEvent>) -> bool {
        let form = self.youmonst_data();
        if let Some(form) = form.filter(|d| notake(d) || nohands(d)) {
            let line = Messages::cannot_throw_form(!notake(form), self.locale);
            say(events, line);
            return false;
        }
        !self.check_capacity(events)
    }

    /// C `obj->otyp == LEASH && obj->leashmon`: a leash tied to a pet.
    pub fn leash_in_use(&self, obj: ItemId) -> bool {
        self.otyp(obj) == Some(K::LEASH) && self.arena.items[obj].obj.leashmon != 0
    }

    /// Whether `obj` may leave the hero's hands to `verb` it. The saddle she
    /// sits on, which C refuses too, is never in her pack.
    // C: do.c canletgo
    pub(crate) fn canletgo(
        &mut self,
        obj: ItemId,
        verb: &str,
        events: &mut Vec<GameEvent>,
    ) -> bool {
        let one = verb == "throw" && self.arena.items[obj].quantity > 1;
        self.canletgo_part(obj, verb, one, events)
    }

    /// [`Self::canletgo`] with the count that C's getobj leaves in a cursed loadstone's
    /// `corpsenm`: `part` when she named one, for the line says so.
    // C: do.c canletgo
    pub(crate) fn canletgo_part(
        &mut self,
        obj: ItemId,
        verb: &str,
        part: bool,
        events: &mut Vec<GameEvent>,
    ) -> bool {
        let worn = WornMask(WornMask::W_ARMOR.0 | WornMask::W_ACCESSORY.0);
        if self.owornmask(obj).intersects(worn) {
            if !verb.is_empty() {
                self.norep(events, &Messages::canletgo(verb, None, self.locale));
            }
            return false;
        }
        if Some(obj) == self.uwep() && self.welded_learn(self.uwep()) {
            if !verb.is_empty() {
                let hands = self.bimanual(self.uwep());
                self.norep(events, &Messages::canletgo(verb, Some(hands), self.locale));
            }
            return false;
        }
        if self.otyp(obj) == Some(K::LOADSTONE) && self.arena.items[obj].buc == Buc::Cursed {
            if !verb.is_empty() {
                let many = self.arena.items[obj].quantity > 1;
                let line = Messages::cannot_leave_stone(verb, part, many, self.locale);
                say(events, &line);
            }
            self.set_bknown(obj, true);
            return false;
        }
        if self.leash_in_use(obj) {
            if !verb.is_empty() {
                let hand = self.body_part(self.player_id, crate::trap::parts::Part::Hand);
                say(events, &Messages::leash_tied(hand, self.locale));
            }
            return false;
        }
        true
    }
}
