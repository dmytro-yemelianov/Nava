//! `^A`: the last command again, with its answers (cmd.c `do_repeat`). The command is
//! kept as it was given; its thing is found again by its letter and its square by the way
//! to it, for C keeps keys and directions.

use std::collections::VecDeque;

use nethacked_core::{ActionAst, Reply};
use nethacked_i18n::Messages;
use nethacked_types::Coord;

use crate::cmdq::{Cq, Queued};
use crate::events::GameEvent;
use crate::question::repeat::unasked;
use crate::world::{say, SimulationWorld};

/// What `^A` put aside while it runs.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Doagain {
    /// C's `repeat_copy`.
    pub kept: VecDeque<Queued>,
    /// Its one command is taken off the queue.
    pub started: bool,
}

/// How C names what a command was given: the letters of its things and the way to its
/// square.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Named {
    letters: Vec<char>,
    way: Option<(isize, isize)>,
}

/// A place of an action that numbers a thing of the pack.
enum Thing<'a> {
    Item(&'a mut usize),
    Wand(&'a mut u32),
}

impl Thing<'_> {
    fn get(&self) -> usize {
        match self {
            Self::Item(i) => **i,
            Self::Wand(i) => **i as usize,
        }
    }

    fn set(self, index: usize) {
        match self {
            Self::Item(i) => *i = index,
            Self::Wand(i) => *i = index as u32,
        }
    }
}

/// The places of `action` that number a thing of the pack.
fn things(action: &mut ActionAst) -> Vec<Thing<'_>> {
    use ActionAst as A;
    match action {
        A::Request(inner) => things(inner),
        A::ZapSelectedWand { item_index: i, .. } | A::ZapNowhere { item_index: i } => {
            vec![Thing::Wand(i)]
        }
        action => items(action).into_iter().map(Thing::Item).collect(),
    }
}

fn items(action: &mut ActionAst) -> Vec<&mut usize> {
    use ActionAst as A;
    match action {
        A::Drop(i)
        | A::Wield(i)
        | A::Wear(i)
        | A::Remove(i)
        | A::Read(i)
        | A::Invoke(i)
        | A::BreakWand(i)
        | A::Sacrifice(i)
        | A::Eat(i)
        | A::Rub(i)
        | A::Apply(i)
        | A::TakeOff(i)
        | A::ItemMenu(i)
        | A::EngraveAsk(Some(i))
        | A::Quaff(Some(i)) => vec![i],
        A::EngraveWith { item_index: i, .. }
        | A::PutOn { item: i, .. }
        | A::WieldCount { item: i, .. }
        | A::Throw { item: i, .. }
        | A::DropCount { item: i, .. }
        | A::CallType { item: i, .. }
        | A::NameItem { item: i, .. } => vec![i],
        A::Dip { item_index, potion } => item_index.iter_mut().chain(potion).collect(),
        A::PutInContainer {
            item_index,
            container_index,
        } => vec![item_index, container_index],
        A::TakeFromContainer {
            container_index, ..
        } => vec![container_index],
        A::TakeOffAll(items) => items.iter_mut().collect(),
        _ => Vec::new(),
    }
}

/// The square of `action` that C reaches by a direction.
fn square(action: &mut ActionAst) -> Option<&mut Coord> {
    use ActionAst as A;
    match action {
        A::Request(inner) => square(inner),
        A::MeleeAttack(at) | A::OpenDoor(at) | A::CloseDoor(at) | A::Kick(at) | A::Untrap(at) => {
            Some(at)
        }
        _ => None,
    }
}

/// `action` as the queue keeps it: what C asks of a menu is asked again, and a count is
/// not kept.
fn kept(action: &ActionAst) -> ActionAst {
    let mut action = unasked(action.clone());
    match &mut action {
        ActionAst::Throw { shotlimit, .. } => *shotlimit = None,
        // C takes whatever has the letter by then
        ActionAst::ZapSelectedWand { expected_item, .. } => *expected_item = None,
        _ => {}
    }
    action
}

impl SimulationWorld {
    /// The command and its answers, for `^A`. What it repeats itself is not recorded.
    // C: cmd.c rhack, yn_function
    pub(crate) fn record_repeat(&mut self, action: &ActionAst, menu_requested: bool) {
        if self.moveloop.queue.in_doagain() || *action == ActionAst::Repeat {
            return;
        }
        if matches!(action, ActionAst::SortDiscoveries(_)) {
            return; // the first question of a list that the client shows
        }
        // C: dothrow.c dofire. The way was escaped after the refill: what is repeated is the
        // frontend's `f`, with the answers it had
        let refill = matches!(action, ActionAst::FireRefill { dir: None, .. });
        if refill && self.repeated_client().is_some() {
            return;
        }
        let entry = match action {
            // C: engrave.c doengrave gives no ECMD_CANCEL when a question is left
            ActionAst::Answer(Reply::Quit) if self.asks_to_add() => Queued::Reply(Reply::Quit),
            ActionAst::Answer(Reply::Quit) if self.asks_what_to_engrave() => return,
            // C: a paranoid no leaves the command to be repeated
            ActionAst::Answer(_) if self.asks_beside_the_queue() => return,
            ActionAst::Answer(_) if !self.asks_a_recorded_key() => return,
            ActionAst::Answer(reply) => Queued::Reply(reply.clone()),
            // the turns of a prayer or a faint are no command (C's `rhack` waits for them)
            _ if self.hero_helpless() => return,
            _ => {
                self.cmdq_clear(Cq::Repeat);
                let mut action = kept(action);
                let named = self.named(&mut action);
                if menu_requested {
                    action = ActionAst::Request(Box::new(action));
                }
                Queued::Again(action, named)
            }
        };
        self.cmdq_add(Cq::Repeat, entry);
    }

    fn named(&self, action: &mut ActionAst) -> Named {
        let pack = self.invent();
        let letters = (things(action).into_iter())
            .filter_map(|i| pack.get(i.get()).map(|&o| self.inv_letter(o)))
            .collect();
        let u = self.hero_coord();
        let off = |to: usize, from: usize| to as isize - from as isize;
        let way = square(action).map(|at| (off(at.x, u.x), off(at.y, u.y)));
        Named { letters, way }
    }

    /// The recorded command now; `None` when she no longer has its thing.
    // C: invent.c getobj; cmd.c getdir
    pub(crate) fn again(&self, mut action: ActionAst, named: &Named) -> Option<ActionAst> {
        let pack = self.invent();
        for (thing, letter) in things(&mut action).into_iter().zip(&named.letters) {
            thing.set(pack.iter().position(|&o| self.inv_letter(o) == *letter)?);
        }
        if let (Some(at), Some((dx, dy))) = (square(&mut action), named.way) {
            let u = self.hero_coord();
            *at = Coord::new(u.x.checked_add_signed(dx)?, u.y.checked_add_signed(dy)?)?;
        }
        Some(action)
    }

    /// `#repeat`: the command itself runs from the queue, behind this one.
    // C: cmd.c do_repeat
    pub(crate) fn do_repeat(&mut self, events: &mut Vec<GameEvent>) {
        if self.moveloop.queue.in_doagain() {
            return;
        }
        if self.moveloop.queue.peek(Cq::Repeat).is_none() {
            self.command_failed();
            return self.norep(events, Messages::nothing_to_repeat(self.locale));
        }
        if self.repeated_client().is_some() {
            return; // the frontend runs it
        }
        self.moveloop.queue.begin_doagain();
    }

    /// The key of a `yn` that this time was not asked: C's `getlin` takes it for the line.
    // C: windows.c getlin
    pub(crate) fn leftover_key(
        &mut self,
        query: &str,
        events: &mut Vec<GameEvent>,
    ) -> Option<Reply> {
        let queue = &self.moveloop.queue;
        let key = match queue.peek(queue.current())? {
            Queued::Reply(Reply::Yes) => "y",
            Queued::Reply(Reply::No) => "n",
            Queued::Reply(Reply::Quit) => "q",
            _ => return None,
        };
        self.moveloop.queue.pop();
        say(events, &format!("{query} {key}"));
        Some(Reply::Text(key.into()))
    }
}
