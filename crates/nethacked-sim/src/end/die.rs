//! "Die?", which the explore and the debug mode ask before the end (end.c `done`).
//!
//! C asks in the middle of a turn and goes on from there with the answer. The engine's
//! question ends the step, and the answer plays it again ([`super::kept_step`]).

use nethacked_i18n::DebugLine;

use super::{EndHow, GameEnd, Killer};
use crate::events::GameEvent;
use crate::options::PARANOID_DIE;
use crate::question::{AskQuestion, PendingQuestion, Then};
use crate::world::{say, SimulationWorld};

impl SimulationWorld {
    /// Whether "Die?" waits for its answer: until then the game is over for whatever killed
    /// her, so that the rest of its work does not run on a dead hero.
    pub(crate) fn asks_die(&self) -> bool {
        matches!(
            &self.pending,
            Some(PendingQuestion::Ask(AskQuestion {
                then: Then::Die,
                ..
            }))
        )
    }

    /// Asks "Die?" where C does; whether the game goes on, at the question or after its no.
    // C: part of end.c done
    pub(super) fn done_asks(
        &mut self,
        how: EndHow,
        killer: &Killer,
        events: &mut Vec<GameEvent>,
    ) -> bool {
        if how <= EndHow::Genocided {
            if let Some(answer) = self.host.dies.pop_front() {
                self.at_the_answer(&answer);
                let dies = answer.dies;
                if !dies {
                    self.live_on(how, events);
                }
                return !dies;
            }
        }
        if !(self.wizard() || self.discover()) || how > EndHow::Genocided {
            return false;
        }
        self.ending.game = Some(GameEnd::now(self, how, killer.clone()));
        let prompt = DebugLine::Die.text(self.locale);
        self.paranoid_query(self.paranoid(PARANOID_DIE), prompt, Then::Die);
        true
    }

    /// "Die?" got its answer. The game stays over for the rest of this step, which is played
    /// again.
    pub(crate) fn die_answered(&mut self, dies: bool) {
        self.host.die_said = Some(dies);
    }

    /// What `done` does with the answer.
    // C: part of end.c done
    pub(super) fn after_die(&mut self, dies: bool, end: GameEnd, events: &mut Vec<GameEvent>) {
        match dies {
            true => self.done_for_good(end.how, end.killer, events),
            false => self.live_on(end.how, events),
        }
    }

    /// "OK, so you don't die."
    // C: part of end.c done
    fn live_on(&mut self, how: EndHow, events: &mut Vec<GameEvent>) {
        let line = DebugLine::DontDie(how == EndHow::Choking);
        say(events, line.text(self.locale));
        self.savelife(how, events);
    }
}
