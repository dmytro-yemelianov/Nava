//! [`Seat`]: one game, driven as a player drives it.

use std::collections::VecDeque;

use nethacked_agent::{
    command_for_name, unknown_command_text, AgentSession, Answer, Command, DiscoveryRow,
    EndSummary, InventoryRow,
};
use nethacked_sim::Unreached;
use nethacked_types::Coord;

use crate::ask::ask_of;
use crate::flow::{Open, Prefix, Told};
use crate::play::complaint;
use crate::reading::Read;
use crate::turn::{End, Moved, Outcome, Placed, Square, State, Turn, Used};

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
    /// Where the journey in hand was asked to go.
    pub(crate) destination: Option<Coord>,
}

/// Why a journey ended short when a way to its square is known.
const INTERRUPTED: &str = "something interrupted it";

/// Where a call started.
struct Start {
    turn: u64,
    level: String,
}

/// Whether the command is one that moves.
fn moves(cmd: &Command) -> bool {
    use Command::{Explore, Move, Retravel, Run, Rush, RushMove, ShiftMove, Travel};
    matches!(
        cmd,
        Move(_) | ShiftMove(_) | RushMove(_) | Run | Rush | Travel | Retravel | Explore
    )
}

fn why(unreached: Unreached) -> &'static str {
    match unreached {
        Unreached::Wall => "the target is a wall",
        Unreached::Rock => "the target is rock",
        Unreached::Unseen => "the target has not been seen",
        Unreached::NoWay => "no way is known; a journey does not cross a trap that you know",
    }
}

/// The command of a name of C or of the game's rules, or of one of the eight directions.
fn command_of(session: &AgentSession, name: &str) -> Option<Command> {
    let named = session.command_for_name(name);
    named.or_else(|| command_for_name(&format!("move{name}")))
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
            destination: None,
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

    /// Leaves an open window that only shows, for the command behind it, and tells that in
    /// an entry of `used` with no answer; nothing is lost by it. Any other question stays.
    fn leave_window(&mut self) -> Option<Used> {
        let prompt = &self.open.as_ref()?.prompt;
        let spells = self.session.view().shows_spells();
        if !(spells || prompt.id.starts_with("display_inventory:")) {
            return None;
        }
        let question = match prompt.text.is_empty() {
            true => "(a window, left for this command)".to_string(),
            false => format!("{} (left for this command)", prompt.text),
        };
        // the engine's own question is answered as Escape; the session's is dropped
        if spells {
            self.session.command(Command::Answer, &[Answer::Cancel]);
            self.open = self.engine_question();
        } else {
            self.drop_open();
        }
        Some(Used {
            question,
            answer: None,
        })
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
    /// questions it asks with `answers`, in order. While a question is open nothing runs.
    pub fn command(
        &mut self,
        name: &str,
        count: Option<u32>,
        menu: bool,
        answers: &[Option<String>],
    ) -> Turn {
        if let Some(why) = self.no_command() {
            return self.not_run(why.to_string(), answers);
        }
        let Some(cmd) = command_of(&self.session, name) else {
            let line = unknown_command_text(name, self.session.view().locale());
            return self.not_run(line, answers);
        };
        if self.open.is_none() {
            self.open = self.engine_question();
        }
        let left = self.leave_window();
        if self.open.is_some() {
            let why = format!(
                "A question is open, so `{name}` was not run. Answer it with `answer`; \
                 `answer [null]` leaves it."
            );
            return self.not_run(why, answers);
        }
        let prefix = Prefix {
            menu,
            count: count.filter(|&n| n > 0),
        };
        // what the hero sees about her is not for `^P` to bury the game under
        let mark = (cmd == Command::Lookaround).then(|| self.session.recall_mark());
        let before = self.begin();
        // a journey that asks for no square goes where the engine has it
        let goal = self.session.view().journey_goal(&cmd);
        self.type_prefix(prefix);
        let given: VecDeque<_> = answers.iter().map(Option::as_deref).collect();
        let mut told = Told::default();
        told.used.extend(left);
        let journey = matches!(cmd, Command::Travel | Command::Retravel) || goal.is_some();
        if journey {
            self.destination = goal;
        }
        let (moves, repeat) = (moves(&cmd) || journey, cmd == Command::Repeat);
        let outcome = self.run(cmd, Vec::new(), given, prefix, &mut told);
        if let Some(mark) = mark {
            self.session.forget_since(mark);
        }
        // `^A` moves when what it repeats did
        let moves = moves || (repeat && told.squares > 0);
        self.finish(outcome, told, before, moves.then_some(journey))
    }

    fn not_run(&self, why: String, answers: &[Option<String>]) -> Turn {
        let mut told = Told::say(why);
        told.unused = answers.to_vec();
        self.turn(Outcome::Refused, told)
    }

    /// The turn and the level a call starts in; the places of what was said before it are
    /// let go.
    fn begin(&mut self) -> Start {
        self.session.take_placed();
        let view = self.session.view();
        Start {
            turn: view.turn(),
            level: view.level_key(),
        }
    }

    /// The reply of a call that began at `before` and ran: with the turns that passed,
    /// what a command that moves came to (`journey`: whether it is one; none: it moves not)
    /// and the places of its lines.
    fn finish(
        &mut self,
        outcome: Outcome,
        told: Told,
        before: Start,
        journey: Option<bool>,
    ) -> Turn {
        let ran = told.stepped || matches!(outcome, Outcome::Done);
        let moved = journey.filter(|_| ran).map(|journey| {
            let ended = outcome == Outcome::Done && told.stepped;
            // a square of the level she left says nothing of the one she is on
            let there = self.session.view().level_key() == before.level;
            self.moved(told.squares, journey && ended && there)
        });
        let passed = self.session.view().turn().saturating_sub(before.turn);
        let mut at: Vec<Placed> = Vec::new();
        for (square, message) in self.session.take_placed() {
            let placed = Placed {
                x: square.x,
                y: square.y,
                message,
            };
            if told.messages.contains(&placed.message) && !at.contains(&placed) {
                at.push(placed);
            }
        }
        let mut turn = self.turn(outcome, told);
        (turn.moved, turn.at) = (moved, at);
        turn.turns = (passed > 0).then_some(passed);
        turn
    }

    /// How far a command went, and of a journey that ended short, where it was to go and
    /// why it cannot have come there.
    fn moved(&self, squares: usize, journey: bool) -> Moved {
        let view = self.session.view();
        let hero = view.hero_coord();
        let short = self.destination.filter(|&to| journey && to != hero);
        Moved {
            squares,
            short_of: short.map(|to| format!("{},{}", to.x, to.y)),
            why: short.map(|to| view.why_unreached(to).map_or(INTERRUPTED, why)),
        }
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
            return self.not_run(why.to_string(), answers);
        };
        let (cmd, mut kept, prefix) = (open.cmd.clone(), open.answers.clone(), open.prefix);
        let (prompt, heard) = (open.prompt.clone(), open.said.clone());
        let Some(first) = given.pop_front() else {
            return self.not_run("No answer was given.".into(), answers);
        };
        let before = self.begin();
        let mut told = Told {
            heard,
            ..Told::default()
        };
        let answer = match self.read_for(&prompt, first) {
            Read::Answer(answer) => answer,
            unfit @ (Read::Unfit(_) | Read::Absent(_)) => {
                return self.not_run(complaint(first, &unfit), answers);
            }
            Read::Help => {
                told.took(&prompt, first, None);
                told.window("", self.session.direction_help());
                told.unused = given.into_iter().map(|t| t.map(String::from)).collect();
                return self.turn(Outcome::Ask, told);
            }
        };
        told.took(&prompt, first, Some(&answer));
        told.confirmed(&prompt, &mut given);
        kept.push(answer);
        // the engine asks for the square of a journey that `^A` runs
        let journey = matches!(cmd, Command::Travel | Command::Retravel);
        let journey = journey || self.session.view().asks_travel_goal();
        let moving = (moves(&cmd) || journey).then_some(journey);
        let outcome = self.run(cmd, kept, given, prefix, &mut told);
        self.finish(outcome, told, before, moving)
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
            here: self.session.here(),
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
            used: told.used,
            unused: told.unused,
            turns: None,
            moved: None,
            at: Vec::new(),
            level: self.session.view().level_key(),
            state: self.state(),
            end: self.end.clone(),
            branch: None,
        }
    }
}
