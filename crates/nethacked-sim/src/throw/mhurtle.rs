//! A monster thrown through the air (C dothrow.c `will_hurtle`, `mhurtle`, `mhurtle_step`).

use nethacked_arena::ActorId;
use nethacked_data::mondata::touch_petrifies;
use nethacked_data::{MonsterSize, WornMask};
use nethacked_i18n::monnam::{a_monnam, x_monnam, Article, EXACT_NAME, SUPPRESS_NAME};
use nethacked_i18n::Messages;
use nethacked_types::Coord;
use serde::{Deserialize, Serialize};

use super::flight::isok;
use crate::events::GameEvent;
use crate::mon_types::{MTrap, MmFlags};
use crate::monmove::flags::nodiag;
use crate::mtrap::mintrapflags::{FORCEBUNGLE, HURTLING};
use crate::world::{say, SimulationWorld};

/// The flight of a monster knocked back while a question asked in it waits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Flight {
    pub(crate) mon: ActorId,
    dx: i32,
    dy: i32,
    /// The squares still to fly; at the last it lands.
    left: i32,
}

impl SimulationWorld {
    /// C `will_hurtle(mon, x, y)`: whether `mon` (the hero too) would be
    /// moved to `at` by a push.
    // C: dothrow.c will_hurtle
    pub(crate) fn will_hurtle(&mut self, mon: ActorId, at: Option<Coord>) -> bool {
        let Some(at) = at else {
            return false;
        };
        let flags = MmFlags::IGNOREWATER | MmFlags::IGNORELAVA;
        if mon == self.player_id {
            // C goodpos() with &youmonst
            let you = self.youmonst_data().cloned();
            if you.as_ref().is_some_and(|d| d.size >= MonsterSize::Huge) {
                return false;
            }
            return self.goodpos(at, you.as_ref(), flags);
        }
        if self.mhurtle_stuck(mon) {
            return false;
        }
        self.goodpos_mon(at, mon, flags)
    }

    /// C `mon->data->msize >= MZ_HUGE || mon == u.ustuck || mon->mtrapped`.
    fn mhurtle_stuck(&self, mon: ActorId) -> bool {
        let huge = self.mdat(mon).is_some_and(|d| d.size >= MonsterSize::Huge);
        huge || self.plight.ustuck == Some(mon) || self.arena.actors[mon].mon.mtrapped
    }

    /// C `mhurtle(mon, dx, dy, range)`: a monster moves through the air for
    /// a few squares. What is left of its flight if a question stops it.
    // C: dothrow.c mhurtle
    pub fn mhurtle(
        &mut self,
        mon: ActorId,
        dx: i32,
        dy: i32,
        range: i32,
        events: &mut Vec<GameEvent>,
    ) -> Option<Flight> {
        let mon_moving = self.attack.mon_moving;
        self.wakeup(mon, !mon_moving, events);
        // At the very least, debilitate the monster
        self.arena.actors[mon].movement = 0;
        self.arena.actors[mon].mon.mstun = true;
        // Is the monster stuck or too heavy to push?
        if self.mhurtle_stuck(mon) {
            if self.canseemon(&self.arena.actors[mon]) {
                let view = self.monster_view(mon);
                say(events, &Messages::mon_wont_budge(&view, self.locale));
            }
            return None;
        }
        let (dx, dy) = (dx.signum(), dy.signum());
        if range == 0 || (dx == 0 && dy == 0) {
            return None; // paranoia
        }
        // don't let grid bugs be hurtled diagonally
        if dx != 0 && dy != 0 && self.mdat(mon).is_some_and(nodiag) {
            return None;
        }
        // undetected monster can be moved by your strike
        self.arena.actors[mon].mon.mundetected = false;
        if self.arena.actors[mon].mon.m_ap_type != nethacked_arena::MApType::Nothing {
            self.seemimic(mon, events);
        }
        let left = range;
        self.mhurtle_on(Flight { mon, dx, dy, left }, events)
    }

    /// The flight, or its rest after the answer to a question asked in it, and what the monster
    /// lands in.
    // C: part of dothrow.c mhurtle
    pub(crate) fn mhurtle_on(
        &mut self,
        flight: Flight,
        events: &mut Vec<GameEvent>,
    ) -> Option<Flight> {
        let Flight { mon, dx, dy, .. } = flight;
        let (asked, mon_moving) = (self.turn_asks(), self.attack.mon_moving);
        let mc = self.arena.actors.get(mon)?.coord;
        let mut left = flight.left;
        let end = |from, d: i32| from as isize + (d * left) as isize;
        let cc = (end(mc.x, dx), end(mc.y, dy));
        self.walk_path(mc, cc, |w, x, y| {
            let goes_on = w.mhurtle_step(mon, x, y, events);
            left = if goes_on { left - 1 } else { 0 };
            goes_on && !w.attack_asks(asked)
        });
        if self.attack_asks(asked) {
            return Some(Flight { left, ..flight });
        }
        // a trap on the way may have taken it off the level
        let landed = self.arena.actors.get(mon).filter(|m| !m.is_dead);
        if let Some(at) = landed.map(|m| m.coord) {
            if self.trap_at(at).is_some() {
                self.mintrap(mon, FORCEBUNGLE, events);
            } else {
                self.minliquid(mon, mon_moving, events);
            }
        }
        None
    }

    /// C `mhurtle_step(arg, x, y)`: one square of a monster's flight.
    // C: dothrow.c mhurtle_step
    fn mhurtle_step(
        &mut self,
        mon: ActorId,
        x: isize,
        y: isize,
        events: &mut Vec<GameEvent>,
    ) -> bool {
        let Some(at) = isok(x, y) else {
            return false;
        };
        if self.will_hurtle(mon, Some(at)) && self.m_in_out_region(mon, at, events) {
            if !self.is_usteed(mon) {
                self.arena.actors[mon].coord = at;
            } else {
                // steed is hurtling, move hero which will also move steed
                self.plight.set_u0(self.hero_coord());
                self.u_on_newpos(at);
                self.look_round(events);
            }
            self.set_apparxy(mon);
            if self.level.get_tile(at).is_waterwall() {
                return false;
            }
            let res = self.mintrap(mon, HURTLING, events);
            return !matches!(res, MTrap::Killed | MTrap::Caught | MTrap::Moved);
        }
        if let Some(mtmp) = self.m_at(at).filter(|m| *m != mon) {
            let (a, b) = (&self.arena.actors[mon], &self.arena.actors[mtmp]);
            if self.canseemon(a) || self.canseemon(b) {
                let other = a_monnam(&self.monster_view(mtmp), self.locale);
                let line = Messages::mon_bumps_into(&self.monster_view(mon), &other, self.locale);
                say(events, &line);
            }
            self.wakeup(mtmp, !self.attack.mon_moving, events);
            // check whether 'mon' is turned to stone by touching 'mtmp', and
            // whether 'mtmp' is by being touched by 'mon'
            self.touch_stones(mon, mtmp, !self.attack.mon_moving, events);
            self.touch_stones(mtmp, mon, !self.attack.mon_moving, events);
        } else if at == self.hero_coord() {
            self.mhurtle_into_hero(mon, events);
        }
        false
    }

    /// A monster has caused `mon` to hurtle against the hero (C
    /// `mhurtle_step`).
    // C: dothrow.c mhurtle_step
    fn mhurtle_into_hero(&mut self, mon: ActorId, events: &mut Vec<GameEvent>) {
        let view = self.augmented_view(mon); // Some_Monnam
        say(events, &Messages::mon_bumps_into_you(&view, self.locale));
        self.stop_occupation(events);
        // check whether 'mon' is turned to stone by touching poly'd hero
        let bare = self.which_armor(mon, WornMask::W_ARMU | WornMask::W_ARM | WornMask::W_ARMC);
        if self.hero_touch_petrifies() && bare.is_none() {
            // give poly'd hero credit/blame despite a monster causing it
            self.minstapetrify(mon, true, events);
        }
        let stony = self.mdat(mon).is_some_and(touch_petrifies);
        if stony && !self.hero_body_armored() {
            // "{your,a} hurtling cockatrice" w/o assigned name
            let tame = self.arena.actors[mon].is_tame;
            let article = if tame { Article::Your } else { Article::A };
            let suppress = EXACT_NAME | SUPPRESS_NAME;
            let who = x_monnam(
                &self.exact_view(mon, suppress),
                article,
                Some("hurtling"),
                suppress,
                false,
                self.locale,
            );
            self.instapetrify(&format!("being hit by {who}"), events);
        }
    }

    /// C `mhurtle_step`: `mon` turns to stone by touching `other` without a
    /// shirt, suit or cloak on.
    // C: dothrow.c mhurtle_step
    fn touch_stones(
        &mut self,
        mon: ActorId,
        other: ActorId,
        byplayer: bool,
        events: &mut Vec<GameEvent>,
    ) {
        let bare = self.which_armor(mon, WornMask::W_ARMU | WornMask::W_ARM | WornMask::W_ARMC);
        if self.mdat(other).is_some_and(touch_petrifies) && bare.is_none() {
            self.minstapetrify(mon, byplayer, events);
        }
    }
}
