//! Quitting and the ways about the disclosure: card E1 ports end.c's part.

use nethacked_arena::{ItemLocation, ItemRecord};

use super::{EndHow, Killer};
use crate::ball::OVERRIDE_RESTRICTION;
use crate::events::GameEvent;
use crate::options::DISCLOSURE_OPTIONS;
use crate::props::accessible_at;
use crate::world::SimulationWorld;

/// What she answered `#quit`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Quitting {
    /// Yes to "Switch from the tutorial back to regular play?".
    BackToPlay,
    /// Yes to "Really quit without saving?".
    Yes,
    No,
}

impl SimulationWorld {
    /// `#quit` with the answer the frontend got to its questions.
    // decided: C asks "Dump core?" in the debug mode: C's developers
    // C: end.c done2
    pub fn done2(&mut self, said: Quitting) -> Vec<GameEvent> {
        if said == Quitting::Yes {
            return self.end_game(EndHow::Quit, Killer::default());
        }
        let mut events = Vec::new();
        if self.moveloop.multi > 0 {
            self.nomul();
        }
        if !self.hero_helpless() {
            self.gods.uinvulnerable = false;
            self.moveloop.usleep = 0;
        }
        if said == Quitting::BackToPlay {
            self.abandon_tutorial(&mut events);
            let now = &self.scheduler;
            let mut start = (now.hero_energy, now.turn, now.hero_speed);
            self.after_rhack(&mut start, &mut events);
            self.record_events(&events);
        }
        events
    }

    /// What she was using is used up; what was thrown or kicked, and the ball and the chain off
    /// the map, are put on it.
    // decided: C's `dosave0` calls it too, and what was in use, thrown or kicked matters there
    // only for a save that a hangup makes in the middle of a command: the system. The ball and
    // the chain are `before_dosave`'s
    // C: end.c done_object_cleanup
    pub(crate) fn done_object_cleanup(&mut self, events: &mut Vec<GameEvent>) {
        // restore.c inven_inuse(TRUE)
        for obj in self.invent() {
            if self.arena.items.get(obj).is_some_and(|o| o.obj.in_use) {
                self.useup(obj);
            }
        }
        let here = self.hero_coord();
        let ahead = self.plight.ahead_of(here);
        let ahead = ahead.filter(|&at| accessible_at(self.level.get_tile(at)));
        let at = ahead.unwrap_or(here);
        let thrown = self.attack.thrownobj.take();
        let kicked = self.attack.kickedobj.take();
        for obj in [thrown, kicked].into_iter().flatten() {
            let free = |o: &ItemRecord| o.location == ItemLocation::Limbo;
            if self.arena.items.get(obj).is_some_and(free) {
                self.place_object_with(obj, at, events);
                self.stackobj(obj, events);
            }
        }
        self.ball_onto_the_map(events);
    }

    /// The ball and the chain of a hero swallowed or between levels, which are off the map.
    // C: end.c done_object_cleanup, its ball and chain
    fn ball_onto_the_map(&mut self, events: &mut Vec<GameEvent>) {
        self.lift_covet_and_placebc(OVERRIDE_RESTRICTION, events);
    }

    /// The save that ends the session puts the ball and the chain of a swallowed hero on the
    /// map. One at a question, which C does not have, leaves them.
    // C: save.c dosave0
    pub fn before_dosave(&mut self) -> Vec<GameEvent> {
        let mut events = Vec::new();
        if self.pending.is_none() {
            self.ball_onto_the_map(&mut events);
        }
        events
    }

    /// C `should_query_disclose_option(category, &defquery)`: whether the question is asked, and
    /// its default, or the answer without it.
    // C: end.c should_query_disclose_option
    pub fn should_query_disclose_option(&self, category: char) -> (bool, char) {
        let at = DISCLOSURE_OPTIONS.find(category);
        // decided: C's impossible() line for a category it does not know: C's developers
        match at.and_then(|i| self.options.end.disclose.chars().nth(i)) {
            Some('+') => (false, 'y'),
            Some('#') => (false, 'a'),
            Some('-') => (false, 'n'),
            Some('y') => (true, 'y'),
            Some('?') => (true, 'a'),
            _ => (true, 'n'),
        }
    }
}
