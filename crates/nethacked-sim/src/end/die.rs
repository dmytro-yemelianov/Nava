//! "Die?", which the explore and the debug mode ask before the end (end.c `done`).
//!
//! C asks in the middle of a turn and goes on from there with the answer. The engine's
//! question ends the step, so the answer plays the step again from its start, now known: the
//! random stream and all else are as they were, and only what the step says after the
//! question is new.

use nethacked_core::ActionAst;
use nethacked_i18n::DebugLine;

use super::{EndHow, GameEnd, Killer};
use crate::events::GameEvent;
use crate::options::PARANOID_DIE;
use crate::question::{AskQuestion, PendingQuestion, Then};
use crate::world::{say, SimulationWorld};

/// A step of the explore or the debug mode as it began.
#[derive(Debug, Clone)]
pub(crate) struct KeptStep {
    world: SimulationWorld,
    action: ActionAst,
    menu_requested: bool,
    /// The events of its last play.
    told: Vec<GameEvent>,
    /// The answers "Die?" got in it.
    answers: Vec<bool>,
}

impl SimulationWorld {
    /// The world before the step `action`, or the step that waits at "Die?" for this answer;
    /// none in the normal mode, which does not ask.
    pub(crate) fn keep_step(
        &mut self,
        action: &ActionAst,
        menu_requested: bool,
    ) -> Option<Box<KeptStep>> {
        let waiting = self.host.before_die.take();
        if self.asks_die() || !(self.wizard() || self.discover()) {
            return waiting;
        }
        Some(Box::new(KeptStep {
            world: self.clone(),
            action: action.clone(),
            menu_requested,
            told: Vec::new(),
            answers: Vec::new(),
        }))
    }

    /// The events of the step `kept`: after the answer to its "Die?" it is played again, up to
    /// her next death or its end.
    // C: end.c done, which returns to what killed her
    pub(crate) fn step_lived_through(
        &mut self,
        kept: Option<Box<KeptStep>>,
        mut events: Vec<GameEvent>,
    ) -> Vec<GameEvent> {
        let said = self.host.die_said.take();
        let Some(mut kept) = kept else {
            if let (Some(dies), Some(end)) = (said, self.ending.game.clone()) {
                self.ending.game = None; // a restored game: its step is not known
                self.after_die(dies, end.how, end.killer, &mut events);
            }
            return events;
        };
        if let Some(dies) = said {
            kept.answers.push(dies);
            let mut world = kept.world.clone();
            world.host.dies = kept.answers.clone().into();
            events = world.step_once(kept.action.clone(), kept.menu_requested);
            world.host.dies.clear();
            *self = world;
        }
        if said.is_none() && !kept.told.is_empty() {
            self.host.before_die = Some(kept); // asked again: C wants the whole word
            return events;
        }
        let known = already_told(&events, &kept.told);
        if self.asks_die() {
            kept.told.clone_from(&events);
            self.host.before_die = Some(kept);
        }
        events.split_off(known)
    }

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
            if let Some(dies) = self.host.dies.pop_front() {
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

    // C: part of end.c done
    fn after_die(&mut self, dies: bool, how: EndHow, killer: Killer, events: &mut Vec<GameEvent>) {
        match dies {
            true => self.done_for_good(how, killer, events),
            false => self.live_on(how, events),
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

/// How many of `events` the first play of the step told. The mark of a wound does not count: a
/// blow that her death stopped kept it, and one that goes on puts its own record in its place.
fn already_told(events: &[GameEvent], told: &[GameEvent]) -> usize {
    let counts = |e: &&GameEvent| !matches!(e, GameEvent::HeroHurt);
    let new = events.iter().enumerate().filter(|(_, e)| counts(e));
    new.zip(told.iter().filter(counts))
        .take_while(|((_, e), t)| same_event(e, t))
        .last()
        .map_or(0, |((i, _), _)| i + 1)
}

/// Whether the two plays of a step say the same: a beam that her death stopped goes on when she
/// lives, but was shown.
fn same_event(a: &GameEvent, b: &GameEvent) -> bool {
    let beam = |e: &GameEvent| matches!(e, GameEvent::BeamPropagated { .. });
    a == b || beam(a) && beam(b)
}
