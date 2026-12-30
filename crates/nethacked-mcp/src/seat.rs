//! [`Seat`]: one game, driven as a player drives it.

use std::collections::VecDeque;

use nethacked_agent::{
    command_for_name, unknown_command_text, AgentSession, Command, DiscoveryRow, EndSummary,
    InventoryRow,
};
use nethacked_types::Coord;

use crate::ask::ask_of;
use crate::flow::{Open, Prefix, Told};
use crate::reading::{read, Read};
use crate::turn::{End, Outcome, Square, State, Turn};

const OVER: &str = "The game is over.";
const CLOSED: &str = "The game is saved and closed.";

/// What a host does to the session before the questions of the end.
pub(crate) type BeforeEnd = Box<dyn FnMut(&mut AgentSession)>;

/// A game under its id, and the question it has open.
pub struct Seat {
    game: String,
    pub(crate) session: AgentSession,
    pub(crate) open: Option<Open>,
    pub(crate) end: Option<End>,
    pub(crate) summary: Option<EndSummary>,
    /// The save of the `save` command, which closes the game.
    pub(crate) saved: Option<Vec<u8>>,
    /// What the host does before the questions of the end.
    pub(crate) before_end: Option<BeforeEnd>,
}

/// The command of a name of C, or of one of the eight directions.
fn command_of(name: &str) -> Option<Command> {
    command_for_name(name).or_else(|| command_for_name(&format!("move{name}")))
}

impl Seat {
    /// The seat of the game `game`, new or restored.
    pub fn new(game: impl Into<String>, session: AgentSession) -> Self {
        let mut seat = Self {
            game: game.into(),
            session,
            open: None,
            end: None,
            summary: None,
            saved: None,
            before_end: None,
        };
        seat.open = seat.engine_question();
        seat
    }

    /// The session, for what the server does around the play: options, the end's context.
    pub fn session_mut(&mut self) -> &mut AgentSession {
        &mut self.session
    }

    /// Runs `before` on the session as the game ends, before its questions are asked: the
    /// host gives the date and the record of scores there.
    pub fn before_the_end(&mut self, before: impl FnMut(&mut AgentSession) + 'static) {
        self.before_end = Some(Box::new(before));
    }

    /// Asks what the engine waits on, after the host changed the game (a staged scene).
    pub fn ask_again(&mut self) {
        let asked = self.engine_question();
        if asked.is_none() {
            self.drop_open();
        }
        self.open = asked;
    }

    /// Drops an open question that is not the engine's, and with it what waited for its
    /// command: the `m`, a count and the rest of a count.
    fn drop_open(&mut self) {
        if self.open.take().is_some() {
            self.session.escape_key();
        }
    }

    /// Takes back a save that the host could not keep: the game stays open.
    pub fn reopen(&mut self) {
        self.saved = None;
    }

    /// The save that closed the game, for the server to keep.
    pub fn saved(&self) -> Option<&[u8]> {
        self.saved.as_deref()
    }

    /// The end as the engine tells it: the record and the dumplog.
    pub fn summary(&self) -> Option<&EndSummary> {
        self.summary.as_ref()
    }

    /// The hero has left the game, whether or not its questions are answered.
    pub(crate) fn over(&self) -> bool {
        let view = self.session.view();
        view.game_over() && !view.asks_die()
    }

    /// Runs the command `name` with its `count` and the `m` before it, answering the
    /// questions it asks with `answers`, in order.
    pub fn command(
        &mut self,
        name: &str,
        count: Option<u32>,
        menu: bool,
        answers: &[Option<String>],
    ) -> Turn {
        if let Some(why) = self.no_command() {
            return self.turn(Outcome::Refused, Told::say(why));
        }
        let Some(cmd) = command_of(name) else {
            let line = unknown_command_text(name, self.session.view().locale());
            return self.turn(Outcome::Refused, Told::say(line));
        };
        if let Some(question) = self.session.pending_question() {
            return self.turn(Outcome::Refused, Told::say(question.text));
        }
        self.drop_open();
        let prefix = Prefix {
            menu,
            count: count.filter(|&n| n > 0),
        };
        self.type_prefix(prefix);
        let given: VecDeque<_> = answers.iter().map(Option::as_deref).collect();
        let mut told = Told::default();
        let outcome = self.run(cmd, Vec::new(), given, prefix, &mut told);
        self.turn(outcome, told)
    }

    /// Types the `m` and the count before a command.
    pub(crate) fn type_prefix(&mut self, prefix: Prefix) {
        if prefix.menu {
            self.session.command(Command::Reqmenu, &[]);
        }
        let digits = prefix.count.map(|n| n.to_string()).unwrap_or_default();
        for digit in digits.bytes() {
            self.session.command(Command::Count(digit - b'0'), &[]);
        }
    }

    /// Why no command is taken any more.
    fn no_command(&self) -> Option<&'static str> {
        match () {
            () if self.saved.is_some() => Some(CLOSED),
            () if self.over() => Some(OVER),
            () => None,
        }
    }

    /// Answers the open question, and those that follow it with the rest of `answers`.
    pub fn answer(&mut self, answers: &[Option<String>]) -> Turn {
        let mut given: VecDeque<_> = answers.iter().map(Option::as_deref).collect();
        let Some(open) = &self.open else {
            let why = match () {
                () if self.saved.is_some() => CLOSED,
                () if self.end.is_some() || self.over() => OVER,
                () => "No question is open.",
            };
            return self.turn(Outcome::Refused, Told::say(why));
        };
        let Some(first) = given.pop_front() else {
            return self.turn(Outcome::Refused, Told::say("No answer was given."));
        };
        let answer = match read(&open.prompt, first) {
            Read::Answer(answer) => answer,
            Read::Unfit(how) => return self.turn(Outcome::Refused, Told::say(how)),
            Read::Help => {
                let mut told = Told::default();
                told.window("", self.session.direction_help());
                return self.turn(Outcome::Ask, told);
            }
        };
        let (cmd, mut kept, prefix) = (open.cmd.clone(), open.answers.clone(), open.prefix);
        kept.push(answer);
        let mut told = Told::default();
        let outcome = self.run(cmd, kept, given, prefix, &mut told);
        self.turn(outcome, told)
    }

    /// The state again, with the open question; no time passes.
    pub fn observe(&self) -> Turn {
        let outcome = match () {
            () if self.saved.is_some() => Outcome::Saved,
            () if self.open.is_some() => Outcome::Ask,
            () if self.end.is_some() => Outcome::Ended,
            () => Outcome::Done,
        };
        self.turn(outcome, Told::default())
    }

    /// What `;` says of the square; `None` outside the map. It changes nothing.
    pub fn look_at(&self, x: usize, y: usize) -> Option<String> {
        Coord::new(x, y).map(|at| self.session.farlook(at))
    }

    /// The pack's rows, as `i` has them.
    pub fn inventory(&self) -> Vec<InventoryRow> {
        self.session.inventory_rows()
    }

    /// The rows of `\`. As in C, to see the list is to have seen what is in it.
    pub fn discoveries(&mut self) -> Vec<DiscoveryRow> {
        self.session.discovery_rows(None)
    }

    /// The ring of `^P`, oldest first.
    pub fn messages(&self) -> Vec<String> {
        self.session.messages()
    }

    fn state(&self) -> State {
        let hero = self.session.view().hero_coord();
        let map = self.session.screen().to_text();
        State {
            turn: self.session.view().turn(),
            status: self.session.status(),
            hero: Square {
                x: hero.x,
                y: hero.y,
            },
            map: map.split('\n').map(str::to_string).collect(),
            things: self.session.things(),
        }
    }

    fn turn(&self, outcome: Outcome, told: Told) -> Turn {
        Turn {
            game: self.game.clone(),
            outcome,
            messages: told.messages,
            windows: told.windows,
            ask: self.open.as_ref().map(|open| ask_of(&open.prompt)),
            state: self.state(),
            end: self.end.clone(),
            branch: None,
        }
    }
}
