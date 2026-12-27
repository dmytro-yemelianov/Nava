//! The look commands' agent side: what a client shows under its cursor, and where the
//! cursor of a `getpos` prompt starts. What `;` and `/` say is the engine's
//! ([`nethacked_sim::SimulationWorld::screen_description`]); `:` is in [`crate::here`].

// Every error is an Ask or a Refused reply, never the large Done.
#![allow(clippy::result_large_err)]

use nethacked_i18n::Messages;
use nethacked_sim::question::{ItemsAsk, PendingQuestion};
use nethacked_sim::{ActionAst, SimulationWorld};
use nethacked_types::Coord;

use crate::command::{refuse, Answer, Plan, Prompt, PromptKind, Reply};
use crate::getobj::Answers;
use crate::session::AgentSession;

impl AgentSession {
    /// The line that `;` would say of `c`, for a client that shows what is
    /// under its cursor. It looks in a copy of the game: nothing is drawn and
    /// the hero learns nothing.
    pub fn farlook(&self, c: Coord) -> String {
        self.world().clone().screen_description(c)
    }

    /// What map symbol `symbol` can be (C `pager.c dowhatis`, by symbol).
    pub fn whatis(&self, symbol: char) -> Vec<String> {
        vec![self.world().symbol_description(symbol)]
    }

    /// Where the cursor of the `getpos` prompt `prompt_id` starts: for travel
    /// the goal still cached (C `iflags.travelcc`), for a polearm or a hook
    /// the square the engine chose, else the hero.
    // C: cmd.c dotravel, apply.c use_pole, use_grapple
    pub fn cursor_start(&self, prompt_id: &str) -> Coord {
        if let ("question:answer", Some(PendingQuestion::Position(q))) =
            (prompt_id, &self.world().pending)
        {
            return q.from;
        }
        if let ("question:answer", Some(PendingQuestion::Items(q))) =
            (prompt_id, &self.world().pending)
        {
            if let ItemsAsk::PoleWhere { from, .. } | ItemsAsk::GrappleWhere { from, .. } = q.ask {
                return from;
            }
        }
        let (x, y) = self.world().move_ctx.travelcc;
        let cached = prompt_id == "getpos:travel" && x > 0; // C isok: x >= 1
        let hero = || self.player_coord().unwrap_or(Coord::new_unchecked(0, 0));
        if cached {
            Coord::new_unchecked(x as usize, y as usize)
        } else {
            hero()
        }
    }

    // C: pager.c doquickwhatis
    pub(crate) fn glance(&mut self, answers: &mut Answers) -> Result<Plan, Reply> {
        let text = Messages::pick_location(false, self.world().locale);
        let c = ask_position("glance", text, answers)?;
        Ok(Plan::Act(ActionAst::Glance(Some(c))))
    }
}

/// A place on the map; `text` says which. Anything else ends the command.
// C: getpos.c getpos
pub(crate) fn ask_position(cmd: &str, text: &str, answers: &mut Answers) -> Result<Coord, Reply> {
    match answers.take() {
        None => Err(Reply::Ask(Prompt {
            id: format!("getpos:{cmd}"),
            text: text.into(),
            kind: PromptKind::Position,
        })),
        Some(Answer::Position(c)) => Ok(*c),
        Some(_) => Err(refuse("")),
    }
}

/// The objects under the hero at `c`, top first, as `look_here` names them:
/// `doname`, which observes each (C `invent.c look_here`).
pub(crate) fn floor_names(w: &mut SimulationWorld, c: Coord) -> Vec<String> {
    let ids = w.arena.items_at_floor(c);
    ids.iter().map(|&id| w.doname_observe(id)).collect()
}
