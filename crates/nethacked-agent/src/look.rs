//! The look commands' agent side: what a client shows under its cursor, and where the
//! cursor of a `getpos` prompt starts. What `;` and `/` say is the engine's
//! ([`nethacked_sim::SimulationWorld::screen_description`]); `:` is in [`crate::here`].

// Every error is an Ask or a Refused reply, never the large Done.
#![allow(clippy::result_large_err)]

use nethacked_i18n::{GetposGoal, Messages};
use nethacked_sim::question::{ItemsAsk, PendingQuestion};
use nethacked_sim::{ActionAst, SimulationWorld};
use nethacked_types::Coord;

use crate::command::{refuse, Answer, Plan, Prompt, PromptKind, Reply};
use crate::getobj::Answers;
use crate::getpos_keys::GetposCursor;
use crate::session::AgentSession;

/// [`AgentSession::cursor_tip`].
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct CursorTip {
    pub window: Vec<String>,
    pub line: String,
}

impl AgentSession {
    /// The line that `;` would say of `c`, for a client that shows what is
    /// under its cursor. It looks in a copy of the game: nothing is drawn and
    /// the hero learns nothing.
    pub fn farlook(&self, c: Coord) -> String {
        self.world().clone().screen_description(c)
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

    /// The square the cursor of the question `text` goes to for `key`, one of C's `getpos`
    /// keys that is no step: a symbol of the map (`<`, `_`), or a key for the next monster,
    /// object, door or the like. A key that picks gives the square the cursor starts on.
    /// `None`: no such key; `Some(None)`: nothing of its kind is shown.
    // C: getpos.c getpos
    pub fn cursor_jump(&mut self, prompt_id: &str, text: &str, key: char) -> Option<Option<Coord>> {
        let mut cursor = GetposCursor::open(self, prompt_id, text);
        let start = cursor.at();
        match key {
            '.' | ',' | ';' | ':' => Some(Some(start)),
            '@' => Some(self.player_coord()),
            'm' | 'M' | 'o' | 'O' | 'd' | 'D' | 'x' | 'X' | 'a' | 'A' | 'z' | 'Z' => {
                let step = cursor.key(self, key);
                step.menu
                    .is_none()
                    .then_some((step.at != start).then_some(step.at))
            }
            // these move the cursor by steps
            'h'
            | 'j'
            | 'k'
            | 'l'
            | 'y'
            | 'u'
            | 'b'
            | 'n'
            | 'H'
            | 'J'
            | 'K'
            | 'L'
            | 'Y'
            | 'U'
            | 'B'
            | 'N'
            | '0'..='9' => None,
            _ => self.world().getpos_symbol(key, start),
        }
    }

    /// What C shows when a cursor first opens for the prompt `prompt_id`, `text`: the
    /// window of its tip and the line that then stands over the map. `None`: no tip.
    // C: getpos.c getpos; hack.c handle_tip
    pub fn cursor_tip(&mut self, prompt_id: &str, text: &str) -> Option<CursorTip> {
        let goal = self.cursor_goal(prompt_id);
        let window = self.world_mut().getpos_tip()?;
        let locale = self.world().locale;
        let line = goal.map_or_else(
            || text.to_string(),
            |g| Messages::move_cursor_to(g.text(locale), locale),
        );
        let line = match self.world().options.verbose {
            true => format!("{}  {line}", Messages::cursor_instructions(locale)),
            false => line,
        };
        self.remember_lines(std::slice::from_ref(&line));
        Some(CursorTip { window, line })
    }

    /// The line over the map as a cursor opens with no tip: the question's `text`, then,
    /// unless `verbose` is off, where its instructions are.
    // C: getpos.c getpos
    pub fn cursor_line(&self, text: &str) -> String {
        let note = Messages::cursor_instructions(self.world().locale);
        match self.world().options.verbose {
            true if text.is_empty() => note.to_string(),
            true => format!("{text}  {note}"),
            false => text.to_string(),
        }
    }

    /// What the prompt `prompt_id` asks for, where its line does not name it.
    pub(crate) fn cursor_goal(&self, prompt_id: &str) -> Option<GetposGoal> {
        match prompt_id {
            "getpos:travel" => Some(GetposGoal::Destination),
            "getpos:glance" => Some(GetposGoal::Location),
            "question:answer" => self.world().asked_goal(),
            _ => None,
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
        Some(Answer::Position(c) | Answer::Pick(c, _)) => Ok(*c),
        Some(_) => {
            answers.failed = cmd == "travel"; // C: cmd.c dotravel
            Err(refuse(""))
        }
    }
}

/// The objects under the hero at `c`, top first, as `look_here` names them:
/// `doname`, which observes each (C `invent.c look_here`).
pub(crate) fn floor_names(w: &mut SimulationWorld, c: Coord) -> Vec<String> {
    let ids = w.arena.items_at_floor(c);
    ids.iter().map(|&id| w.doname_observe(id)).collect()
}
