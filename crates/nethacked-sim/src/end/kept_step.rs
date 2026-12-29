//! The step that "Die?" waits in, which its answer plays again.
//!
//! The step is played from its start, now with the answer known: the random stream and all
//! else are as they were, and only what the step says after the question is new. A save made
//! at the question holds the step too.

use nethacked_core::ActionAst;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::calendar::Clock;
use crate::events::GameEvent;
use crate::history::Realtime;
use crate::world::{Host, LoadError, SimulationWorld};

/// The field of a save that holds the step.
const FIELD: &str = "kept_step";

/// An answer of "Die?", and the time of the host when it was given.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct DieAnswer {
    pub dies: bool,
    clock: Clock,
    urealtime: Realtime,
}

#[cfg(feature = "oracle")]
impl DieAnswer {
    /// A "no" at the time of `world`'s host: of a call replayed alone, which no step holds.
    pub(crate) fn no(world: &SimulationWorld) -> Self {
        Self {
            dies: false,
            clock: world.clock.clone(),
            urealtime: world.progress.history.urealtime,
        }
    }
}

/// A step of the explore or the debug mode as it began.
#[derive(Debug, Clone)]
pub(crate) struct KeptStep {
    world: SimulationWorld,
    action: ActionAst,
    menu_requested: bool,
    /// The answers "Die?" got in it.
    answers: Vec<DieAnswer>,
    /// "Die?" waits in it.
    waits: bool,
}

/// [`KeptStep`] in a save made while "Die?" waits.
#[derive(Serialize, Deserialize)]
struct SavedStep {
    world: Value,
    action: ActionAst,
    menu_requested: bool,
    answers: Vec<DieAnswer>,
}

impl KeptStep {
    /// The step with the answers so far, up to her next death or its end, in a world of
    /// `host`: the world after it, and all its events.
    fn play(&self, host: &Host) -> (SimulationWorld, Vec<GameEvent>) {
        let mut world = self.world.clone();
        world.host = host.clone();
        world.host.dies = self.answers.clone().into();
        let events = world.step_once(self.action.clone(), self.menu_requested);
        world.host.dies.clear();
        (world, events)
    }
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
            answers: Vec::new(),
            waits: false,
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
            // asked outside a step: nothing goes on after her death
            if let (Some(dies), Some(end)) = (said, self.ending.game.take_if(|_| said.is_some())) {
                self.after_die(dies, end, &mut events);
            }
            return events;
        };
        if let Some(dies) = said {
            let (_, told) = kept.play(&self.host);
            kept.answers.push(DieAnswer {
                dies,
                clock: self.clock.clone(),
                urealtime: self.progress.history.urealtime,
            });
            let (world, again) = kept.play(&self.host);
            *self = world;
            events = again;
            events.drain(..already_told(&events, &told));
        } else if kept.waits {
            self.host.before_die = Some(kept); // asked again: C wants the whole word
            return events;
        }
        if self.asks_die() {
            kept.waits = true;
            self.host.before_die = Some(kept);
        }
        events
    }

    /// The host's time is that of the answer: C reads its clock after the question, and a game
    /// loaded there may be in a later session.
    pub(super) fn at_the_answer(&mut self, answer: &DieAnswer) {
        self.turn_clock(answer.clock.clone(), false);
        let history = &mut self.progress.history;
        history.urealtime = answer.urealtime;
        if let Some(start) = answer.urealtime.start_timing {
            history.birthday.get_or_insert(start);
        }
    }

    /// Puts the step that waits at "Die?" into `save`, the text of this world.
    pub(crate) fn save_kept_step(&self, save: String) -> Result<String, serde_json::Error> {
        let Some(kept) = &self.host.before_die else {
            return Ok(save);
        };
        let step = SavedStep {
            world: serde_json::from_str(&kept.world.to_save_json()?)?,
            action: kept.action.clone(),
            menu_requested: kept.menu_requested,
            answers: kept.answers.clone(),
        };
        let mut save: Value = serde_json::from_str(&save)?;
        save[FIELD] = serde_json::to_value(step)?;
        serde_json::to_string(&save)
    }

    /// Takes the step that waits at "Die?" out of `save`, the text of this world.
    pub(crate) fn load_kept_step(&mut self, save: &str) -> Result<(), LoadError> {
        if !self.asks_die() {
            return Ok(());
        }
        let bad = |e: serde_json::Error| LoadError::Json(e.to_string());
        let mut save: Value = serde_json::from_str(save).map_err(bad)?;
        let step = save[FIELD].take();
        if step.is_null() {
            return Ok(()); // asked outside a step
        }
        let step: SavedStep = serde_json::from_value(step).map_err(bad)?;
        let (rules, of) = (self.ruleset.clone(), &self.ruleset_ref);
        self.host.before_die = Some(Box::new(KeptStep {
            world: SimulationWorld::from_save_json(&step.world.to_string(), rules, of)?,
            action: step.action,
            menu_requested: step.menu_requested,
            answers: step.answers,
            waits: true,
        }));
        Ok(())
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
