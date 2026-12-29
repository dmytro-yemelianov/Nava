//! The rest of the turn of a monster whose attack asked the hero a question: "Where do you want
//! to be teleported?" and "Become what kind of monster?" of a touch or a wand, "Die?" of a blow.
//!
//! C waits inside `mattacku` with its frames on the stack. Here each of them that has something
//! left to do keeps its locals in [`AskerRest`], from the inside out, and returns; the answer
//! runs them from the inside out too, and then the monsters that have not moved
//! ([`crate::turn_rest::TurnStage::Monsters`]). The questions of `bribe` and `doseduce` have
//! their own frames (`question/monster.rs`).

use nethacked_arena::ActorId;
use nethacked_types::{Attack, Coord};
use serde::{Deserialize, Serialize};

use super::mattacku::Round;
use crate::events::GameEvent;
use crate::mhitm_ad::MhitmData;
use crate::mon_types::MMove;
use crate::mturn::flee::Reach;
use crate::mturn::post::Step;
use crate::throw::Flight;
use crate::world::SimulationWorld;

/// What the frames of C still had to do for the monster that asks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AskerRest {
    /// The monster whose turn waits.
    pub(crate) mon: ActorId,
    /// `mhitm_knockback`'s `knockdistance`: she has flown, and has still to land.
    pub(crate) knocked: Option<i32>,
    /// `mhitm_knockback`'s `mdef`, the steed knocked back in her place, which she may have
    /// lost in the flight: it has still to land.
    pub(crate) steed: Option<ActorId>,
    /// What is left of that flight.
    pub(crate) flight: Option<Flight>,
    /// `hitmu`'s locals.
    pub(crate) hit: Option<HitRest>,
    /// `mattacku`'s locals.
    pub(crate) round: Option<Round>,
    /// `m_move`'s locals, when the pet's `dog_move` attacked and asked: `postmov` follows.
    pub(crate) pet: Option<Step>,
    /// `dochug`'s `status`, when `m_move` attacked and asked: the rest of the turn follows.
    pub(crate) moving: Option<MMove>,
    /// `dochug`'s `inrange`, `nearby` and `scared`.
    pub(crate) reach: Option<Reach>,
    /// `dochugw`'s square of the monster before its turn, and whether the hero saw it then.
    pub(crate) chugw: Option<(Coord, bool)>,
}

/// The locals of C `hitmu` at the call that asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct HitRest {
    pub mattk: Attack,
    pub mhm: MhitmData,
    /// C `olduasmon`.
    pub olduasmon: Option<usize>,
    pub at: HitStage,
}

/// The call of `hitmu` that asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum HitStage {
    /// `mhitm_adtyping`.
    Typed,
    /// `mhitm_knockback`.
    Knocked,
    /// `mdamageu`.
    Damaged,
}

impl SimulationWorld {
    /// Whether an attack of the monsters' turn has asked, when no question waited before it
    /// (`asked`).
    pub(crate) fn attack_asks(&self, asked: bool) -> bool {
        !asked && self.turn_asks() && !self.monster_asks() && self.attack.mon_moving
    }

    /// The place for the locals of the frames of `mon`'s turn: a new one when the record at
    /// hand is another monster's.
    pub(crate) fn asker_rest(&mut self, mon: ActorId) -> &mut AskerRest {
        let kept = self.attack.asker.take().filter(|a| a.mon == mon);
        self.attack.asker.insert(kept.unwrap_or(AskerRest {
            mon,
            knocked: None,
            steed: None,
            flight: None,
            hit: None,
            round: None,
            pet: None,
            moving: None,
            reach: None,
            chugw: None,
        }))
    }

    /// `m_move` stops after the `dog_move` of a pet that asked: whether it did. `asked`: a
    /// question waited before it.
    pub(crate) fn pet_asks(&mut self, step: Step, asked: bool) -> bool {
        if asked {
            return false;
        }
        if let Some(r) = self.monster_resume() {
            r.pet = Some(step);
            return true;
        }
        let asks = self.attack_asks(asked);
        if asks {
            self.asker_rest(step.mon).pet = Some(step);
        }
        asks
    }

    /// The rest of `m_move`, a pet's `postmov`, and of `dochug` after it. True when `mon` died.
    // C: monmove.c m_move, dochug
    pub(crate) fn move_goes_on(
        &mut self,
        mon: ActorId,
        pet: Option<Step>,
        mut status: MMove,
        events: &mut Vec<GameEvent>,
    ) -> bool {
        if !self.hero_in_play() {
            return false;
        }
        if let Some(step) = pet {
            let lives = self.arena.actors.get(mon).is_some_and(|m| !m.is_dead);
            if !self.pet_asks(step, false) && lives {
                status = self.postmov_of(step, status, events);
            }
        }
        !self.move_asks(mon, false, status) && self.dochug_moved(mon, status, events)
    }

    /// `dochug` stops after `m_move`, which came to `status` and in which `mon` attacked and
    /// asked: whether it did. `asked`: a question waited before the move.
    pub(crate) fn move_asks(&mut self, mon: ActorId, asked: bool, status: MMove) -> bool {
        if asked {
            return false;
        }
        if let Some(r) = self.monster_resume() {
            r.moving = Some(status);
            return true;
        }
        let asks = self.attack_asks(asked);
        if asks {
            self.asker_rest(mon).moving = Some(status);
        }
        asks
    }

    /// `dochug` stops after `mattacku`, which asked: whether it did.
    pub(crate) fn chug_asks(&mut self, mon: ActorId, reach: Reach) -> bool {
        if let Some(r) = self.monster_resume() {
            r.reach = Some((reach.inrange, reach.nearby, reach.scared));
            return true;
        }
        let asker = self.attack.asker.as_mut().filter(|a| a.mon == mon);
        asker.map(|a| a.reach = Some(reach)).is_some()
    }

    /// `dochugw` stops after `dochug`, in which a monster asked: whether it did.
    pub(crate) fn chugw_asks(&mut self, mon: ActorId, before: (Coord, bool)) -> bool {
        if let Some(r) = self.monster_resume() {
            r.chugw = Some(before);
            return true;
        }
        let asker = self.attack.asker.as_mut().filter(|a| a.mon == mon);
        asker.map(|a| a.chugw = Some(before)).is_some()
    }

    /// The rest of the asker's turn once the question is answered. Whether another question
    /// stopped it again.
    // C: mhitu.c hitmu, mattacku; monmove.c dochug, dochugw
    pub(crate) fn asker_goes_on(&mut self, events: &mut Vec<GameEvent>) -> bool {
        let Some(rest) = self.attack.asker.take() else {
            return false;
        };
        let mon = rest.mon;
        if self.arena.actors.get(mon).is_none() {
            return false;
        }
        if let Some(distance) = rest.knocked {
            self.knocked_silly(mon, distance, events);
        }
        if let Some(steed) = rest.steed {
            if let Some(flight) = rest.flight {
                let flight = self.mhurtle_on(flight, events);
                if self.turn_asks() {
                    self.attack.asker = Some(AskerRest { flight, ..rest });
                    return true;
                }
            }
            self.target_silly(mon, steed);
        }
        let mut died = self.attacks_go_on(rest.hit, rest.round, mon, events);
        if let Some(status) = rest.moving.filter(|_| !died) {
            died = self.move_goes_on(mon, rest.pet, status, events);
        }
        if let Some(reach) = rest.reach {
            if self.turn_asks() {
                self.chug_asks(mon, reach);
            } else if !died && self.hero_in_play() {
                died = self.after_attacks(mon, reach, events);
            }
        }
        if let Some((from, saw)) = rest.chugw {
            if !self.chugw_asks(mon, (from, saw)) {
                self.dochugw_after(mon, from, saw, died, events);
            }
        }
        self.turn_asks()
    }

    /// The rest of `hitmu` and `mattacku`: whether the attacker is gone. They may ask again.
    // C: mhitu.c hitmu, mattacku
    fn attacks_go_on(
        &mut self,
        hit: Option<HitRest>,
        round: Option<Round>,
        mon: ActorId,
        events: &mut Vec<GameEvent>,
    ) -> bool {
        let struck = hit.map(|h| self.hitmu_goes_on(mon, h, events));
        if self.turn_asks() {
            self.asker_rest(mon).round = round;
            return false;
        }
        let Some(mut r) = round else {
            return false;
        };
        if let Some(struck) = struck {
            r.sum[r.i] = struck;
        }
        let gone = match self.slot_struck(&r) {
            Some(gone) => gone,
            None => {
                let next = r.i + 1;
                self.mattacku_slots(&mut r, next, events)
            }
        };
        self.attack.hitmsg_cur = None;
        gone
    }
}
