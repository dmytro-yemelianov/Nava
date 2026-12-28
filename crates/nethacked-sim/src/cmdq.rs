//! C's two command queues (cmd.c `cmdq_add_*`, `cmdq_pop`): `CQ_CANNED`, what a
//! command leaves to be done next, and `CQ_REPEAT`, the last command with its answers
//! for `^A`. A queued command takes its object and its way from the entries behind it,
//! and so does every question it asks. Neither queue is saved, as in C.
//! `^A` itself is in `doagain.rs`.

use std::collections::VecDeque;

use nethacked_arena::ItemId;
use nethacked_core::{ActionAst, GoldUse, Reply};
use nethacked_i18n::Messages;
use nethacked_types::{Coord, Direction};
use serde::{Deserialize, Serialize};

use crate::doagain::{Doagain, Named};
use crate::events::GameEvent;
use crate::invent::itemactions::PURSE;
use crate::invent::{compactify, letters::GOLD_SYM};
use crate::question::{dir_key, AskForm, PendingQuestion, QuestionKind, QuestionRow, Said, Then};
use crate::trap::pits::xytodir;
use crate::untrap::GetobjOk;
use crate::world::{say, SimulationWorld};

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
    /// `f` from the item menu, which asks its way when its turn comes.
    Fire,
    /// The command that `^A` repeats.
    Again(ActionAst, Named),
    /// An answer of it.
    Reply(Reply),
}

/// What a command that asks for its object still takes from the queue: kept with the
/// question, which is saved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Behind {
    Key(char),
    Dir(i8, i8, i8),
}

/// C's `gc.command_queue` and `gi.in_doagain`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CommandQueue {
    canned: VecDeque<Queued>,
    repeat: VecDeque<Queued>,
    /// `^A` is at work: the entries come from the repeat queue.
    doagain: Option<Doagain>,
}

impl CommandQueue {
    fn of(&mut self, q: Cq) -> &mut VecDeque<Queued> {
        match q {
            Cq::Canned => &mut self.canned,
            Cq::Repeat => &mut self.repeat,
        }
    }

    /// C `gi.in_doagain`.
    pub fn in_doagain(&self) -> bool {
        self.doagain.is_some()
    }

    /// `^A` begins: the entries come from the repeat queue, which is kept.
    // C: cmd.c do_repeat
    pub(crate) fn begin_doagain(&mut self) {
        self.doagain = Some(Doagain {
            kept: self.repeat.clone(),
            started: false,
        });
    }

    /// `^A` ends once its one command is done; whether it did.
    // C: cmd.c do_repeat
    pub(crate) fn end_doagain(&mut self) -> bool {
        let Some(done) = self.doagain.take_if(|d| d.started) else {
            return false;
        };
        self.repeat = done.kept;
        true
    }

    /// A cancelled command leaves nothing to be done and is not repeated.
    // C: cmd.c reset_cmd_vars
    pub(crate) fn clear_both(&mut self) {
        self.canned.clear();
        self.repeat.clear();
    }

    /// Nothing is left to be done or to be repeated, not even what `^A` put aside.
    // C: allmain.c moveloop_core, cmdq_clear of both queues
    pub(crate) fn forget_all(&mut self) {
        self.clear_both();
        if let Some(doagain) = &mut self.doagain {
            doagain.kept.clear();
        }
    }

    /// The queue in use.
    pub fn current(&self) -> Cq {
        match self.in_doagain() {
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
        if let Some(doagain) = &mut self.doagain {
            doagain.started = true;
        }
        self.of(q).pop_front()
    }

    /// `action` is the next command; of `^A` it is the one that runs.
    pub(crate) fn run_next(&mut self, action: ActionAst) {
        if let Some(doagain) = &mut self.doagain {
            doagain.started = false;
        }
        let q = self.current();
        self.of(q).push_front(Queued::Action(action));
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

/// `cmd` of the gold, or of `count` of it.
fn gold_action(cmd: Canned, count: Option<u32>, dir: Option<Direction>) -> ActionAst {
    ActionAst::Gold(match cmd {
        Canned::Throw => GoldUse::Throw { count, dir },
        _ => GoldUse::Drop { count },
    })
}

/// The action of `cmd` on the carried object at `idx`, or on `count` of it; `dir` is the
/// queued way.
fn canned_action(cmd: Canned, idx: usize, count: Option<u32>, dir: Option<Direction>) -> ActionAst {
    match cmd {
        Canned::Apply => ActionAst::Apply(idx),
        Canned::Rub => ActionAst::Rub(idx),
        Canned::Drop => match count {
            Some(count) => ActionAst::DropCount { item: idx, count },
            None => ActionAst::Drop(idx),
        },
        Canned::Wield => ActionAst::Wield(idx),
        Canned::Wear => ActionAst::Wear(idx),
        Canned::TakeOff => ActionAst::TakeOff(idx),
        Canned::Eat => ActionAst::Eat(idx),
        Canned::Read => ActionAst::Read(idx),
        Canned::Quaff => ActionAst::Quaff(Some(idx)),
        Canned::Invoke => ActionAst::Invoke(idx),
        Canned::Dip => ActionAst::Dip {
            item_index: Some(idx),
            potion: None,
        },
        Canned::Throw => ActionAst::Throw {
            item: idx,
            count,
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
    /// frontend that runs it itself with [`Self::step_queued`], also while `^A` is at work.
    pub fn cmdq_pop_action(&mut self) -> Option<ActionAst> {
        let canned = self.moveloop.queue.of(Cq::Canned);
        if !matches!(canned.front(), Some(Queued::Action(_))) {
            return None;
        }
        match canned.pop_front() {
            Some(Queued::Action(action)) => Some(action),
            _ => None,
        }
    }

    /// Runs what is queued, once the hero can act: a waiting question takes its
    /// answer from the queue, else the next command runs.
    // C: cmd.c rhack
    pub(crate) fn run_canned(&mut self, events: &mut Vec<GameEvent>) {
        while self.hero_in_play() {
            if self.pending.is_some() {
                let Some(reply) = self.queued_answer(events) else {
                    return;
                };
                events.extend(self.step_player_action(ActionAst::Answer(reply)));
                continue;
            }
            if self.moveloop.queue.end_doagain() {
                continue;
            }
            if self.hero_helpless() {
                return;
            }
            match self.moveloop.queue.pop() {
                None => return,
                Some(Queued::Again(action, named)) => {
                    let action = self.again(action, &named);
                    if let Some(action) = action.and_then(|a| self.asked_anew(a, events)) {
                        events.extend(self.step_player_action(action));
                    }
                }
                Some(Queued::Action(action)) => events.extend(self.step_player_action(action)),
                Some(Queued::Command(cmd)) => self.run_command(cmd, events),
                Some(Queued::Fire) => self.fire_deed(events),
                Some(Queued::Reply(reply)) => {
                    events.extend(self.step_player_action(ActionAst::Answer(reply)));
                }
                // a key that no command asked for
                // not modelled: C takes the `y` that a menu of a square leaves behind a
                // command which did not ask (`#tip` with a menu, eating, a drink) for the key
                // of the step northwest; the player did not ask for that step (GR36-11)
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
                    Some(idx) => self.run_on(cmd, Some(idx), None, events),
                    None => self.cmdq_clear(Cq::Canned),
                }
            }
            Some(Queued::UserInput) => self.ask_canned_object(cmd, events),
            _ => self.cmdq_clear(Cq::Canned),
        }
    }

    /// `cmd` of the object at `idx`, `None` for the gold, or of `count` of it, with the
    /// queued way if it takes one.
    fn run_on(
        &mut self,
        cmd: Canned,
        idx: Option<usize>,
        count: Option<u32>,
        events: &mut Vec<GameEvent>,
    ) {
        let mut dir = None;
        if cmd == Canned::Throw {
            if let Some(&Queued::Dir { dx, dy, dz }) = self.moveloop.queue.peek(Cq::Canned) {
                self.moveloop.queue.of(Cq::Canned).pop_front();
                let (dx, dy) = (dx.signum(), dy.signum());
                if dz == 0 && xytodir(dx.into(), dy.into()).is_none() {
                    return; // the queue has no way, and C's getdir fails
                }
                dir = Some(way(dx, dy, dz));
            }
        }
        let action = match idx {
            Some(idx) => canned_action(cmd, idx, count, dir),
            None => gold_action(cmd, count, dir),
        };
        events.extend(self.step_player_action(action));
    }

    /// The things of the pack that `cmd` takes, each with whether its prompt names it; the
    /// gold, [`PURSE`], is the first.
    // C: invent.c getobj, any_obj_ok; dothrow.c throw_ok; potion.c dip_ok
    fn canned_things(&self, cmd: Canned) -> Vec<(ItemId, bool)> {
        let fit = |&otmp: &ItemId| match cmd {
            Canned::Throw => self.throw_ok(otmp),
            Canned::Dip => self.dip_ok(Some(otmp)),
            // every other one comes with its letter
            _ => GetobjOk::Suggest,
        };
        let rows = self.invent().into_iter().filter_map(|o| match fit(&o) {
            GetobjOk::Suggest => Some((o, true)),
            GetobjOk::Downplay => Some((o, false)),
            _ => None,
        });
        let gold = matches!(cmd, Canned::Drop | Canned::Throw) && self.player_gold > 0;
        let gold = gold.then(|| (PURSE(), true));
        gold.into_iter().chain(rows).collect()
    }

    /// The object of a queued command that the player names.
    // C: invent.c getobj
    fn ask_canned_object(&mut self, cmd: Canned, events: &mut Vec<GameEvent>) {
        let verb = match cmd {
            Canned::Throw => "throw",
            Canned::Dip => "dip",
            Canned::Drop => "drop",
            _ => "use or apply",
        };
        let things = self.canned_things(cmd);
        if things.is_empty() {
            self.cmdq_clear(Cq::Canned);
            return say(events, &Messages::nothing_to(verb, self.locale));
        }
        let named = things.iter().filter(|thing| thing.1);
        let gold = QuestionRow {
            item: PURSE(),
            letter: GOLD_SYM,
            text: self.purse_name().unwrap_or_default(),
        };
        let row = |item| match item == PURSE() {
            true => gold.clone(),
            false => self.pack_row(item),
        };
        let letters: Vec<char> = named.map(|thing| row(thing.0).letter).collect();
        let prompt = Messages::getobj_prompt(verb, &compactify(&letters), self.locale);
        let rows = things.iter().map(|thing| row(thing.0)).collect();
        let heads = Vec::new();
        let canned = self.moveloop.queue.of(Cq::Canned);
        let behind = match canned.front() {
            Some(&Queued::Key(key)) => Some(Behind::Key(key)),
            Some(&Queued::Dir { dx, dy, dz }) => Some(Behind::Dir(dx, dy, dz)),
            _ => None,
        };
        if behind.is_some() {
            canned.pop_front();
        }
        self.ask(
            prompt,
            AskForm::Menu { rows, heads },
            Then::CannedObject { cmd, behind },
        );
    }

    /// The object the player named for `cmd`, which goes on with what was `behind` it.
    // C: invent.c getobj, with the count of its menu
    pub(crate) fn canned_object_named(
        &mut self,
        cmd: Canned,
        behind: Option<Behind>,
        said: Said,
        events: &mut Vec<GameEvent>,
    ) {
        let picked = match said {
            Said::Picks(picks) => picks.first().copied(),
            _ => None,
        };
        let thing = picked.and_then(|(row, n)| {
            let (thing, _) = *self.canned_things(cmd).get(row)?;
            Some((thing, (n > 0).then_some(n)))
        });
        let Some((thing, count)) = thing else {
            return self.cmdq_clear(Cq::Canned);
        };
        if let Some(behind) = behind {
            let entry = match behind {
                Behind::Key(key) => Queued::Key(key),
                Behind::Dir(dx, dy, dz) => Queued::Dir { dx, dy, dz },
            };
            self.moveloop.queue.of(Cq::Canned).push_front(entry);
        }
        let idx = self.invent().iter().position(|&o| o == thing);
        if cmd == Canned::Throw && idx.is_some() && count.is_some_and(|n| n > 1) {
            say(events, Messages::only_throw_one(self.locale));
            return self.ask_canned_object(cmd, events);
        }
        self.run_on(cmd, idx, count, events);
    }

    /// The question is for the object of a queued command.
    fn names_canned_object(&self) -> bool {
        matches!(&self.pending, Some(PendingQuestion::Ask(q)) if matches!(q.then, Then::CannedObject { .. }))
    }

    /// The queued answer to the waiting question; `None` when the player is to give it.
    // C: cmd.c yn_function, getdir; getpos.c getpos
    fn queued_answer(&mut self, events: &mut Vec<GameEvent>) -> Option<Reply> {
        let view = self.pending_question()?;
        if self.asks_what_to_engrave() && self.moveloop.queue.in_doagain() {
            return self.leftover_key(&view.text, events);
        }
        let asked = self.moveloop.queue.in_doagain() && !self.asks_a_recorded_key();
        if asked || self.asks_beside_the_queue() {
            return None;
        }
        // a command behind the question waits for the player's answer, and so does what
        // a command takes once its object is named
        let queue = &self.moveloop.queue;
        if self.names_canned_object()
            || matches!(
                queue.peek(queue.current())?,
                Queued::Command(_) | Queued::Action(_) | Queued::Fire | Queued::Again(..)
            )
        {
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
