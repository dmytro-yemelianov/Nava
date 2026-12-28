//! C `pick_lock`: the hero applies a key, a lock pick or a credit card, or
//! opens a locked door with the one she has (autounlock).

use nethacked_arena::{ActorId, ItemId};
use nethacked_data::{ItemKindId as K, MonsterSpeciesId as M, RoleId};
use nethacked_i18n::objnam::{self, ObjView};
use nethacked_i18n::{BoxVerb, DoorHands, LockWork, Messages, NoLock, NoLonger};
use nethacked_types::{Coord, DoorState, Tile};

use super::context::picktyp;
use super::{DID_NOTHING, DID_SOMETHING, LEARNED_SOMETHING};
use crate::attributes::Attr;
use crate::events::GameEvent;
use crate::occupation::Occupation;
use crate::options::{AUTOUNLOCK_APPLY_KEY, AUTOUNLOCK_UNTRAP};
use crate::question::{Aim, LockStage};
use crate::sight::UTrapType;
use crate::world::{say, SimulationWorld};
use nethacked_arena::MApType;

/// The chance a tool has each move, by the dexterity and the role of the hero.
struct Odds {
    card: (i32, i32),
    pick: (i32, i32),
    key: i32,
}

/// `pick_lock`'s odds over a box, and at a door.
const BOX_ODDS: Odds = Odds {
    card: (1, 20),
    pick: (4, 25),
    key: 75,
};
const DOOR_ODDS: Odds = Odds {
    card: (2, 20),
    pick: (3, 30),
    key: 70,
};

impl SimulationWorld {
    /// C `pick_lock(pick, rx, ry, container)`. With `at` or `container` it is
    /// autounlock's; without them (`Coord` 0, 0) she is asked for a direction.
    /// 0: no time passes. It returns 0 also where it asks: the answer goes on,
    /// and spends the time.
    /// Without a tool (C's `dummypick`, of no type) it is for autounlock's untrap.
    // C: lock.c pick_lock
    pub(crate) fn pick_lock(
        &mut self,
        pick: impl Into<Option<ItemId>>,
        at: Coord,
        container: Option<ItemId>,
        events: &mut Vec<GameEvent>,
    ) -> i32 {
        let pick = pick.into();
        let typ = picktyp(self.otyp(pick));
        // check whether we're resuming an interrupted previous attempt
        if self.carry.xlock.usedtime != 0 && typ == self.carry.xlock.picktyp {
            return self.resume_picking(pick, events);
        }
        let (loc, card) = (self.locale, self.otyp(pick) == Some(K::CREDIT_CARD));
        if self.hero_nohands() {
            let tool = pick.map_or(String::new(), |p| self.doname_observe(p));
            say(events, &Messages::no_hands_to_hold(&tool, loc));
            return DID_NOTHING;
        }
        if let Some(stuck) = self.plight.ustuck.filter(|_| self.plight.uswallow) {
            let who = self.mon_nam(&self.arena.actors[stuck].clone());
            say(events, &Messages::cannot_unlock_engulfer(card, &who, loc));
            return DID_NOTHING;
        }
        if let Some(pick) = pick.filter(|_| at.x == 0 && container.is_none()) {
            let prompt = Messages::in_what_direction(loc).into();
            self.ask_direction(prompt, pick, Aim::PickLock);
            return DID_NOTHING;
        }
        self.pick_lock_at(pick, (at, 0), Some(container), events)
    }

    /// `pick_lock` of an attempt that was interrupted.
    // C: lock.c pick_lock
    fn resume_picking(&mut self, pick: Option<ItemId>, events: &mut Vec<GameEvent>) -> i32 {
        let loc = self.locale;
        let gone = if self.hero_nohands() {
            Some(match self.otyp(pick) {
                Some(K::LOCK_PICK) => NoLonger::HoldPick,
                Some(K::CREDIT_CARD) => NoLonger::HoldCard,
                _ => NoLonger::HoldKey,
            })
        } else {
            let boxed = self.carry.xlock.container.is_some();
            let reached = !self.plight.uswallow && (!boxed || self.can_reach_floor(true));
            (!reached).then_some(NoLonger::ReachLock)
        };
        if let Some(what) = gone {
            say(events, Messages::no_longer(what, loc));
            self.reset_pick();
            return LEARNED_SOMETHING;
        }
        let act = self.lock_action();
        say(events, &Messages::lock_work(LockWork::Resume, act, loc));
        self.carry.xlock.magic_key = pick.is_some_and(|p| self.is_magic_key(p));
        self.moveloop.occupation = Some(Occupation::PickingLock(act));
        DID_SOMETHING
    }

    /// `pick_lock` once she knows where: at `at`, `dz` up or down. `auto` is
    /// autounlock's, with its container.
    // C: lock.c pick_lock
    pub(crate) fn pick_lock_at(
        &mut self,
        pick: Option<ItemId>,
        (at, dz): (Coord, i32),
        auto: Option<Option<ItemId>>,
        events: &mut Vec<GameEvent>,
    ) -> i32 {
        let loc = self.locale;
        if let Some(pick) = pick.filter(|_| at != self.hero_coord()) {
            return self.pick_door_lock(pick, at, auto.is_some(), events);
        }
        // pick lock on a container
        let tile = self.level.get_tile(at);
        if dz < 0 && auto.is_none() {
            let levitating = self.levitation();
            say(events, Messages::no_lock(NoLock::Above { levitating }, loc));
            return LEARNED_SOMETHING;
        } else if tile.is_lava() {
            let tool = pick.map_or(String::new(), |p| self.yname_observe(p));
            say(events, &Messages::would_melt(&tool, loc));
            return LEARNED_SOMETHING;
        } else if tile.is_pool() && !self.plight.uinwater {
            self.say_hliquid(Messages::no_lock(NoLock::Water, loc), "water", events);
            return LEARNED_SOMETHING;
        }
        self.pick_box_lock(pick, None, auto, events)
    }

    /// `pick_lock`'s loop over the boxes she stands on, from the one after
    /// `after`, which she declined.
    // C: lock.c pick_lock
    pub(crate) fn pick_box_lock(
        &mut self,
        pick: Option<ItemId>,
        after: Option<ItemId>,
        auto: Option<Option<ItemId>>,
        events: &mut Vec<GameEvent>,
    ) -> i32 {
        let loc = self.locale;
        let Some(b) = self.next_box_here(after, auto.flatten()) else {
            if after.is_none() {
                say(events, Messages::no_lock(NoLock::Here, loc));
            }
            return LEARNED_SOMETHING; // decided against all boxes
        };
        if !self.can_reach_floor(true) {
            let name = self.the_xname_observe(b);
            say(events, &Messages::cannot_reach_from_up_here(&name, loc));
            return LEARNED_SOMETHING;
        }
        if auto.is_some() && self.unlock_checks_trap(true, events) {
            let item = &self.arena.items[b];
            if !item.trap_known {
                let name = self.yname_observe(b);
                let prompt = Messages::check_box_for_trap(&name, loc);
                self.ask_lock(prompt, LockStage::CheckBox { pick, b });
                return DID_NOTHING;
            }
            if item.trapped {
                self.untrap(false, self.hero_coord(), Some(b), events);
                return DID_SOMETHING; // even if no trap found
            }
        }
        self.ask_box_lock(pick, b, auto.is_some())
    }

    /// Whether autounlock's untrap comes before the lock.
    // C: lock.c pick_lock
    fn unlock_checks_trap(&mut self, check_floor: bool, events: &mut Vec<GameEvent>) -> bool {
        self.options.autounlock & AUTOUNLOCK_UNTRAP != 0
            && self.could_untrap(false, check_floor, events) != 0
    }

    /// `pick_lock`'s question about the lock of the box `b`. Autounlock with
    /// apply-key asks only if there is a tool; without it, it asks as `doapply`.
    // C: lock.c pick_lock
    pub(crate) fn ask_box_lock(&mut self, pick: Option<ItemId>, b: ItemId, auto: bool) -> i32 {
        let loc = self.locale;
        let prompt = if auto && self.options.autounlock & AUTOUNLOCK_APPLY_KEY != 0 {
            let Some(pick) = pick else {
                return DID_NOTHING;
            };
            self.unlock_it_with(pick)
        } else {
            let item = &self.arena.items[b];
            let verb = match self.otyp(pick) {
                _ if item.obj.obroken => BoxVerb::Fix,
                _ if !item.locked => BoxVerb::Lock,
                Some(K::LOCK_PICK) => BoxVerb::Pick,
                _ => BoxVerb::Unlock,
            };
            self.box_question(b, Messages::box_here_question(verb, loc))
        };
        self.ask_lock(prompt, LockStage::Box { pick, b, auto });
        DID_NOTHING
    }

    /// Autounlock's question, where a long name is shortened to fit.
    // C: lock.c pick_lock
    fn unlock_it_with(&mut self, pick: ItemId) -> String {
        let (prefix, suffix, last_r) = Messages::unlock_it_with(self.locale);
        let whose = self.whose(pick);
        let yname = |v: &ObjView, l| objnam::yname(v, whose, l);
        let simple = |v: &ObjView, l| objnam::ysimple_name(v, whose, l);
        self.safe_qbuf_observe(prefix, suffix, pick, &yname, Some(&simple), last_r)
    }

    /// The next box of the pile under her, after `after`; with `only`, that
    /// one.
    pub(crate) fn next_box_here(
        &self,
        after: Option<ItemId>,
        only: Option<ItemId>,
    ) -> Option<ItemId> {
        let pile = self.arena.items_at_floor(self.hero_coord());
        let from = after.map_or(0, |a| {
            pile.iter()
                .position(|o| *o == a)
                .map_or(pile.len(), |i| i + 1)
        });
        let is_box = |o: &ItemId| self.otyp(*o).is_some_and(crate::identify::is_box);
        let wanted = |o: &ItemId| only.is_none_or(|b| *o == b) && is_box(o);
        pile[from..].iter().copied().find(wanted)
    }

    /// "There is `<a box>` here; ..?": the question names the box and then she
    /// knows its lock.
    pub(super) fn box_question(
        &mut self,
        b: ItemId,
        (prefix, suffix, last_r): (&str, &str, &str),
    ) -> String {
        let (doname, simple) = (&objnam::doname, Some(&objnam::ansimpleoname as _));
        let prompt = self.safe_qbuf_observe(prefix, suffix, b, doname, simple, last_r);
        self.arena.items[b].obj.lknown = true;
        prompt
    }

    /// `pick_lock` when she wants this box.
    // C: lock.c pick_lock
    pub(crate) fn pick_this_box(
        &mut self,
        pick: Option<ItemId>,
        b: ItemId,
        auto: bool,
        events: &mut Vec<GameEvent>,
    ) -> i32 {
        let (loc, otyp) = (self.locale, self.otyp(pick));
        if self.arena.items[b].obj.obroken {
            let tool = pick.map_or(String::new(), |p| self.ansimpleoname(p));
            say(events, &Messages::cannot_fix_lock(&tool, loc));
            return LEARNED_SOMETHING;
        }
        if otyp == Some(K::CREDIT_CARD) && !self.arena.items[b].locked {
            // credit cards are only good for unlocking
            let tool = K::CREDIT_CARD.obj_index();
            let line = Messages::cannot_do_that_with(&self.simple_typename(tool), loc);
            say(events, &line);
            return LEARNED_SOMETHING;
        }
        // for !autounlock, apply already did touch check
        if pick.is_some_and(|p| auto && !self.touch_artifact(p, events)) {
            return DID_SOMETHING;
        }
        let mut chance = self.lock_odds(otyp, &BOX_ODDS);
        if self.is_cursed(b) {
            chance /= 2;
        }
        (self.carry.xlock.container, self.carry.xlock.door) = (Some(b), None);
        self.start_picking(pick, chance, events)
    }

    /// The chance of `otyp` to turn a lock in a move (C's `ch`).
    fn lock_odds(&self, otyp: Option<K>, odds: &Odds) -> i32 {
        let dex = self.acurr(Attr::Dex);
        let rogue = i32::from(self.role_is(RoleId::Rogue));
        match otyp {
            Some(K::CREDIT_CARD) => odds.card.0 * dex + odds.card.1 * rogue,
            Some(K::LOCK_PICK) => odds.pick.0 * dex + odds.pick.1 * rogue,
            Some(K::SKELETON_KEY) => odds.key + dex,
            _ => 0,
        }
    }

    /// The end of `pick_lock`: the occupation begins.
    // C: lock.c pick_lock
    fn start_picking(
        &mut self,
        pick: Option<ItemId>,
        chance: i32,
        events: &mut Vec<GameEvent>,
    ) -> i32 {
        if let Some(pick) = pick {
            self.arti_speak(pick, events);
        }
        let magic_key = pick.is_some_and(|p| self.is_magic_key(p));
        let typ = picktyp(self.otyp(pick));
        let x = &mut self.carry.xlock;
        (x.chance, x.picktyp, x.magic_key, x.usedtime) = (chance, typ, magic_key, 0);
        self.moveloop.occupation = Some(Occupation::PickingLock(self.lock_action()));
        DID_SOMETHING
    }

    /// `pick_lock` not at the hero's location: the lock in an adjacent door.
    // C: lock.c pick_lock
    fn pick_door_lock(
        &mut self,
        pick: ItemId,
        at: Coord,
        auto: bool,
        events: &mut Vec<GameEvent>,
    ) -> i32 {
        let (loc, blind) = (self.locale, self.blind());
        if self.plight.utrap != 0 && self.plight.utraptype == UTrapType::Pit {
            say(events, Messages::door_out_of_hands(DoorHands::InPit, loc));
            return DID_NOTHING;
        }
        if let Some(mtmp) = self.m_at(at) {
            if self.monster_at_the_lock(mtmp, pick, events) {
                return LEARNED_SOMETHING;
            }
        }
        let Tile::Door { state, trapped } = *self.level.get_tile(at) else {
            // this is probably only relevant when blind
            let learned = self.blind_feels_for_door(at, events);
            say(
                events,
                match self.is_drawbridge_wall(at) {
                    Some(_) => Messages::no_lock(NoLock::Drawbridge { blind }, loc),
                    None => Messages::no_door_there(blind, loc),
                },
            );
            return if learned {
                LEARNED_SOMETHING
            } else {
                DID_NOTHING
            };
        };
        let line = match state {
            // C compares the whole doormask: a trap makes it another
            DoorState::NoDoor | DoorState::Broken if !trapped => Messages::this_door(state, loc),
            DoorState::Open if !trapped => Messages::no_lock(NoLock::OpenDoor, loc),
            _ => {
                if self.unlock_checks_trap(false, events) {
                    let prompt = Messages::check_door_for_trap(loc).into();
                    self.ask_lock(prompt, LockStage::CheckDoor { pick, at, auto });
                    return DID_NOTHING;
                }
                return self.ask_door_lock(pick, at, auto, events);
            }
        };
        say(events, line);
        LEARNED_SOMETHING
    }

    /// `pick_lock`'s question about the lock of the door at `at`.
    // C: lock.c pick_lock
    pub(crate) fn ask_door_lock(
        &mut self,
        pick: ItemId,
        at: Coord,
        auto: bool,
        events: &mut Vec<GameEvent>,
    ) -> i32 {
        let loc = self.locale;
        let locked = matches!(
            self.level.get_tile(at),
            Tile::Door {
                state: DoorState::Locked,
                ..
            }
        );
        // credit cards are only good for unlocking
        if self.otyp(pick) == Some(K::CREDIT_CARD) && !locked {
            say(events, Messages::cannot_lock_with_card(loc));
            return LEARNED_SOMETHING;
        }
        let prompt = if auto {
            self.unlock_it_with(pick)
        } else {
            Messages::lock_or_unlock_it(locked, loc).into()
        };
        self.ask_lock(prompt, LockStage::Door { pick, at });
        DID_NOTHING
    }

    /// `pick_lock`'s monster in the doorway: whether it ends the attempt.
    // C: lock.c pick_lock
    fn monster_at_the_lock(
        &mut self,
        mtmp: ActorId,
        pick: ItemId,
        events: &mut Vec<GameEvent>,
    ) -> bool {
        let m = self.arena.actors[mtmp].clone();
        let posing = matches!(m.mon.m_ap_type, MApType::Furniture | MApType::Object);
        if self.canseemon(&m) && !posing {
            let oracle = self.mdat(mtmp).is_some_and(|d| d.id == Some(M::ORACLE));
            let card = self.otyp(pick) == Some(K::CREDIT_CARD);
            if card && (m.mon.isshk || oracle) {
                say(events, Messages::no_checks_no_credit(self.locale));
            } else {
                let who = self.mon_nam(&m);
                let line = Messages::would_not_appreciate_that(&who, self.locale);
                say(events, &line);
            }
            return true;
        }
        if !self.is_door_mappear(mtmp) {
            return false;
        }
        // "The door actually was a <mimic>!"
        self.stumble_onto_mimic(mtmp, events);
        // mimic might keep the key (50% chance, 10% for PYEC or MKoT)
        self.maybe_absorb_item(mtmp, pick, (50, 10), events);
        true
    }

    /// `pick_lock` when she wants the door's lock.
    // C: lock.c pick_lock
    pub(crate) fn pick_this_door(
        &mut self,
        pick: ItemId,
        at: Coord,
        auto: bool,
        events: &mut Vec<GameEvent>,
    ) -> i32 {
        // for !autounlock, apply already did touch check
        if auto && !self.touch_artifact(pick, events) {
            return DID_SOMETHING;
        }
        let chance = self.lock_odds(self.otyp(pick), &DOOR_ODDS);
        (self.carry.xlock.door, self.carry.xlock.container) = (Some(at), None);
        self.start_picking(Some(pick), chance, events)
    }
}
