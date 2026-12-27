//! C's two command queues (cmd.c `cmdq_add_*`, `cmdq_pop`): `CQ_CANNED`, what a
//! command leaves to be done next, and `CQ_REPEAT`, the last command with its answers
//! for `^A`. A queued command takes its object and its way from the entries behind it,
//! and so does every question it asks. Neither queue is saved, as in C.

use std::collections::VecDeque;

use nethacked_core::{ActionAst, Reply};
use nethacked_types::{Coord, Direction};

use crate::dig::DIR_KEYS;
use crate::events::GameEvent;
use crate::question::{AskForm, QuestionKind, Then};
use crate::trap::pits::DIRS;
use crate::world::SimulationWorld;

/// Which queue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cq {
    Canned,
    Repeat,
}

/// A command that still needs its object: the next entry names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Canned {
    Apply,
    Rub,
    Drop,
    Wield,
    Wear,
    TakeOff,
    Eat,
    Read,
    Quaff,
    Invoke,
    Sacrifice,
    /// Its way is the entry after the object.
    Throw,
    Dip,
}

/// One entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Queued {
    Command(Canned),
    /// A command that needs nothing more.
    Action(ActionAst),
    /// An inventory letter, or the answer to a question.
    Key(char),
    Dir {
        dx: i8,
        dy: i8,
        dz: i8,
    },
    /// The player answers this one.
    UserInput,
    /// An answer of the command that `^A` repeats.
    Reply(Reply),
}

/// C's `gc.command_queue` and `gi.in_doagain`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CommandQueue {
    canned: VecDeque<Queued>,
    repeat: VecDeque<Queued>,
    /// `^A` is at work: the entries come from the repeat queue.
    pub in_doagain: bool,
}

impl CommandQueue {
    fn of(&mut self, q: Cq) -> &mut VecDeque<Queued> {
        match q {
            Cq::Canned => &mut self.canned,
            Cq::Repeat => &mut self.repeat,
        }
    }

    fn current(&self) -> Cq {
        match self.in_doagain {
            true => Cq::Repeat,
            false => Cq::Canned,
        }
    }

    /// `cmdq_add_ec`, `cmdq_add_key`, `cmdq_add_dir`, `cmdq_add_userinput`.
    // C: cmd.c cmdq_add_ec
    pub fn add(&mut self, q: Cq, entry: Queued) {
        self.of(q).push_back(entry);
    }

    /// The top entry of the queue in use.
    // C: cmd.c cmdq_pop
    pub fn pop(&mut self) -> Option<Queued> {
        let q = self.current();
        self.of(q).pop_front()
    }

    /// The top entry, left there.
    // C: cmd.c cmdq_peek
    pub fn peek(&self, q: Cq) -> Option<&Queued> {
        match q {
            Cq::Canned => self.canned.front(),
            Cq::Repeat => self.repeat.front(),
        }
    }

    // C: cmd.c cmdq_clear
    pub fn clear(&mut self, q: Cq) {
        self.of(q).clear();
    }
}

/// The action of `cmd` on the carried object at `idx`; `dir` is the queued way.
fn canned_action(cmd: Canned, idx: usize, dir: Option<Direction>) -> ActionAst {
    match cmd {
        Canned::Apply => ActionAst::Apply(idx),
        Canned::Rub => ActionAst::Rub(idx),
        Canned::Drop => ActionAst::Drop(idx),
        Canned::Wield => ActionAst::Wield(idx),
        Canned::Wear => ActionAst::Wear(idx),
        Canned::TakeOff => ActionAst::TakeOff(idx),
        Canned::Eat => ActionAst::Eat(idx),
        Canned::Read => ActionAst::Read(idx),
        Canned::Quaff => ActionAst::Quaff(Some(idx)),
        Canned::Invoke => ActionAst::Invoke(idx),
        Canned::Sacrifice => ActionAst::Sacrifice(idx),
        Canned::Dip => ActionAst::Dip {
            item_index: Some(idx),
            potion: None,
        },
        Canned::Throw => ActionAst::Throw {
            item: idx,
            count: None,
            shotlimit: None,
            dir,
        },
    }
}

/// The compass way, or up or down, of a queued direction.
fn way(dx: i8, dy: i8, dz: i8) -> Direction {
    match dz {
        0 => Direction::all_compass()
            .into_iter()
            .find(|d| d.delta() == (isize::from(dx), isize::from(dy)))
            .unwrap_or(Direction::None),
        z if z > 0 => Direction::Down,
        _ => Direction::Up,
    }
}

/// C `gc.Cmd.dirchars` for a queued direction.
fn dir_key(dx: i8, dy: i8, dz: i8) -> String {
    let flat = (i32::from(dx), i32::from(dy));
    match (dz, DIRS.iter().position(|d| (d.0, d.1) == flat)) {
        (1.., _) => ">".into(),
        (..=-1, _) => "<".into(),
        (0, Some(nth)) if nth < DIR_KEYS.len() => DIR_KEYS[nth].to_string(),
        _ => ".".into(),
    }
}

impl SimulationWorld {
    /// Adds an entry to a queue; a card's only way to leave something to be done.
    pub fn cmdq_add(&mut self, q: Cq, entry: Queued) {
        self.moveloop.queue.add(q, entry);
    }

    /// Forgets what a queue holds.
    pub fn cmdq_clear(&mut self, q: Cq) {
        self.moveloop.queue.clear(q);
    }

    /// The next canned command that needs nothing more, taken off the queue by a
    /// frontend that runs it itself with [`Self::step_queued`].
    pub fn cmdq_pop_action(&mut self) -> Option<ActionAst> {
        match self.moveloop.queue.peek(Cq::Canned) {
            Some(Queued::Action(_)) => match self.moveloop.queue.pop() {
                Some(Queued::Action(action)) => Some(action),
                _ => None,
            },
            _ => None,
        }
    }

    /// The command and its answers, for `^A`. A queued answer is not recorded.
    // C: cmd.c rhack, yn_function
    pub(crate) fn record_repeat(&mut self, action: &ActionAst) {
        let queue = &mut self.moveloop.queue;
        match action {
            _ if queue.in_doagain => {}
            ActionAst::Repeat => {}
            ActionAst::Answer(reply) => queue.add(Cq::Repeat, Queued::Reply(reply.clone())),
            _ => {
                queue.clear(Cq::Repeat);
                queue.add(Cq::Repeat, Queued::Action(action.clone()));
            }
        }
    }

    /// Runs what is queued, once the hero can act: a waiting question takes its
    /// answer from the queue, else the next command runs.
    // C: cmd.c rhack
    pub(crate) fn run_canned(&mut self, events: &mut Vec<GameEvent>) {
        while self.hero_in_play() {
            if self.pending.is_some() {
                let Some(reply) = self.queued_answer() else {
                    return;
                };
                events.extend(self.step_player_action(ActionAst::Answer(reply)));
                continue;
            }
            if self.hero_helpless() {
                return;
            }
            match self.moveloop.queue.pop() {
                None => return,
                Some(Queued::Action(action)) => events.extend(self.step_player_action(action)),
                Some(Queued::Command(cmd)) => self.run_command(cmd, events),
                Some(Queued::Reply(reply)) => {
                    events.extend(self.step_player_action(ActionAst::Answer(reply)));
                }
                // a key that no command asked for
                Some(_) => return self.cmdq_clear(Cq::Canned),
            }
        }
    }

    /// A queued command: its object is the key behind it, or the player's to name.
    // C: invent.c getobj
    fn run_command(&mut self, cmd: Canned, events: &mut Vec<GameEvent>) {
        match self.moveloop.queue.pop() {
            Some(Queued::Key(letter)) => {
                let carried = self.invent().into_iter();
                match carried
                    .map(|o| self.inv_letter(o))
                    .position(|c| c == letter)
                {
                    Some(idx) => self.run_on(cmd, idx, events),
                    None => self.cmdq_clear(Cq::Canned),
                }
            }
            Some(Queued::UserInput) => self.ask_canned_object(cmd),
            _ => self.cmdq_clear(Cq::Canned),
        }
    }

    /// `cmd` of the object at `idx`, with the queued way if it takes one.
    pub(crate) fn run_on(&mut self, cmd: Canned, idx: usize, events: &mut Vec<GameEvent>) {
        let mut dir = None;
        if cmd == Canned::Throw {
            if let Some(&Queued::Dir { dx, dy, dz }) = self.moveloop.queue.peek(Cq::Canned) {
                self.moveloop.queue.pop();
                dir = Some(way(dx, dy, dz));
            }
        }
        events.extend(self.step_player_action(canned_action(cmd, idx, dir)));
    }

    /// The object of a queued command that the player names.
    // not modelled: the getobj filter of each command (L3)
    fn ask_canned_object(&mut self, cmd: Canned) {
        let rows = self.pack_rows();
        let prompt = "What do you want to use?".to_string();
        let form = AskForm::Menu {
            rows,
            heads: Vec::new(),
        };
        self.ask(prompt, form, Then::CannedObject(cmd));
    }

    /// The queued answer to the waiting question; `None` when the player is to give it.
    // C: cmd.c yn_function, getdir; getpos.c getpos
    fn queued_answer(&mut self) -> Option<Reply> {
        let view = self.pending_question()?;
        // a command behind the question waits for the player's answer
        if matches!(
            self.moveloop.queue.peek(Cq::Canned)?,
            Queued::Command(_) | Queued::Action(_)
        ) {
            return None;
        }
        let entry = self.moveloop.queue.pop()?;
        let reply = match (entry, view.kind) {
            (Queued::UserInput, _) => return None,
            (Queued::Reply(reply), _) => reply,
            (Queued::Key(key), QuestionKind::Text) => Reply::Text(key.to_string()),
            (Queued::Key(key), QuestionKind::Menu) => {
                let row = view.rows.iter().position(|r| r.letter == key)?;
                Reply::Picks(vec![(row, 0)])
            }
            (Queued::Key('y'), _) => Reply::Yes,
            (Queued::Key('n'), _) => Reply::No,
            (Queued::Key('a'), _) => Reply::All,
            (Queued::Key('q' | '\u{1b}'), _) => Reply::Quit,
            (Queued::Dir { dx, dy, dz }, QuestionKind::Text) => Reply::Text(dir_key(dx, dy, dz)),
            (Queued::Dir { dx, dy, .. }, QuestionKind::Position) => {
                let u = self.hero_coord();
                let x = u.x.checked_add_signed(isize::from(dx))?;
                let y = u.y.checked_add_signed(isize::from(dy))?;
                Reply::Position(Coord::new(x, y)?)
            }
            // C: a queued entry that is no answer ends the queue with Escape
            _ => {
                self.cmdq_clear(Cq::Canned);
                Reply::Quit
            }
        };
        Some(reply)
    }
}
