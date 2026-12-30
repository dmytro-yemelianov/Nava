//! What lies under the hero, for `:` and for a client that shows it: the engine's look (C
//! `invent.c look_here`) as lines. They pass no time. An object they name is observed, as
//! C's `doname` observes it; what the hero sees as she walks, the top of each pile near her,
//! the engine observes (`u_on_newpos`, `see_nearby_objects`). The `:` of a blind hero,
//! which may take a move, is the engine's.

use nethacked_core::ActionAst;
use nethacked_i18n::Messages;
use nethacked_sim::LookHere;
use nethacked_sim::{GameEvent, SimulationWorld};

use crate::command::Plan;
use crate::ending::game_over;
use crate::messages::step_messages;
use crate::session::AgentSession;

impl AgentSession {
    /// What lies under the hero (C `invent.c look_here`, as `:` calls it).
    ///
    /// Takes `&mut self`: C `look_here` names each object by `doname`,
    /// which makes it observed, and the engine form needs the world.
    pub fn look_here(&mut self) -> Vec<String> {
        self.look_here_felt().0
    }

    /// What `:` would say lies or stands under the hero, without the line that nothing does;
    /// none when she is blind or inside a monster. The look is made in a copy of the game:
    /// no time passes and she learns nothing.
    // C: invent.c look_here
    pub fn here(&self) -> Vec<String> {
        let w = self.world();
        if self.player_coord().is_none() {
            return Vec::new();
        }
        if w.blind() || w.engulfer().is_some() || game_over(w) {
            return Vec::new();
        }
        let mut copy = w.clone();
        let mut lines = look(&mut copy, &mut Vec::new());
        let nothing = Messages::no_objects_here(copy.locale);
        lines.retain(|line| line != nothing);
        lines
    }

    /// `:` (C `dolook`): the look, and a corpse it feels.
    pub(crate) fn look(&mut self) -> Plan {
        if self.world().blind() {
            return Plan::Act(ActionAst::LookHere);
        }
        let (lines, events) = self.look_here_felt();
        Plan::Felt(lines, events)
    }

    /// [`Self::look_here`] with the events of a cockatrice corpse the hero
    /// feels for (C `feel_cockatrice`); their lines are in the look's.
    pub(crate) fn look_here_felt(&mut self) -> (Vec<String>, Vec<GameEvent>) {
        let here = self.player_coord();
        let w = self.world_mut();
        let mut events = Vec::new();
        let lines = match here {
            Some(_) => look(w, &mut events),
            None => vec![Messages::no_objects_here(w.locale).into()],
        };
        (lines, events)
    }
}

/// The engine's look at the hero's feet as the lines of `:`, those of its window where C
/// opens it, and the events of a cockatrice corpse she feels. C's window of a pile has a
/// blank line, which is left out here.
// C: invent.c look_here
fn look(w: &mut SimulationWorld, events: &mut Vec<GameEvent>) -> Vec<String> {
    let mut seen = Vec::new();
    let (at, window) = w.look_with_window(0, LookHere::default(), &mut seen);
    let after = seen.split_off(at);
    let mut lines = step_messages(&seen, w.player_id, w.locale);
    lines.extend(window.into_iter().filter(|line| !line.is_empty()));
    lines.extend(step_messages(&after, w.player_id, w.locale));
    // the step carries what happened, not the lines again
    let happened = seen.into_iter().chain(after);
    events.extend(happened.filter(|e| !matches!(e, GameEvent::LogMessage { .. })));
    lines
}
