//! Which questions `^A` answers with the keys C recorded, and which it asks again: C keeps
//! the keys of `yn_function`, `getdir` and `getobj` alone.

use nethacked_core::ActionAst;
use nethacked_i18n::Messages;
use nethacked_types::Coord;

use super::{
    AskForm, AskQuestion, DebugAsk, ItemsAsk, ItemsQuestion, MagicAsk, MagicQuestion,
    PendingQuestion, PositionPurpose, PositionQuestion, QuestionKind, Said, Then,
};
use crate::events::GameEvent;
use crate::options::{PARANOID_CONFIRM, PARANOID_PRAY};
use crate::world::{say, SimulationWorld};

/// The line that `getlin` gives to a command which holds it: C asks for it at each `^A`.
// C: engrave.c doengrave; do_name.c do_oname, docall
pub(crate) fn typed_line(action: &mut ActionAst) -> Option<&mut String> {
    use ActionAst as A;
    match action {
        A::Request(inner) => typed_line(inner),
        A::Engrave { text, .. } | A::EngraveWith { text, .. } => Some(text),
        A::NameItem { name, .. } | A::CallType { name, .. } => Some(name),
        _ => None,
    }
}

/// `action` with the line that `said` gives it; `None` when Escape ends the command.
pub(crate) fn with_line(mut action: ActionAst, said: Said) -> Option<ActionAst> {
    let engraves = matches!(
        action,
        ActionAst::Engrave { .. } | ActionAst::EngraveWith { .. }
    );
    *typed_line(&mut action)? = match said {
        Said::Line(line) if !line.starts_with('\u{1b}') => line,
        // C goes on with no text: a wand has spent its charge
        _ if engraves => String::new(),
        _ => return None,
    };
    Some(action)
}

impl PendingQuestion {
    /// The line it waits for is one key: C `getdir`, `getobj` or a `yn_function` that takes
    /// any key. Every other line is C's `getlin`.
    // C: cmd.c getdir, yn_function; invent.c getobj, doorganize_core
    fn one_key(&self) -> bool {
        use {ActionAst as A, ItemsAsk as I, MagicAsk as M, PendingQuestion as P};
        match self {
            P::Direction(_) | P::Charge(_) | P::Untrap(_) => true,
            P::Magic(MagicQuestion { ask, .. }) => {
                matches!(ask, M::CastDirection { .. } | M::MirrorDirection { .. })
            }
            P::Items(ItemsQuestion { ask, .. }) => {
                !matches!(ask, I::GenocideSpecies { .. } | I::GenocideClass { .. })
            }
            P::Ask(AskQuestion { then, .. }) => match then {
                Then::ThereWay | Then::WhatDoes => true,
                Then::ItemActions { action, .. } => match action {
                    Some(A::Adjust { count, .. }) => *count != Some(0), // else the amount
                    action => matches!(action, Some(A::PutOn { .. } | A::Dip { .. })),
                },
                _ => false,
            },
            _ => false,
        }
    }
}

impl SimulationWorld {
    /// The question is C's `paranoid_ynq`, whose answer is neither recorded nor taken from a
    /// queue, or one of a command that `^A` asks anew.
    // C: cmd.c paranoid_ynq, yn_function without `addcmdq`
    pub(crate) fn asks_beside_the_queue(&self) -> bool {
        use {MagicAsk as M, PendingQuestion as P};
        match &self.pending {
            Some(P::Attack(_) | P::Trap(_)) => true,
            Some(P::Magic(q)) => matches!(q.ask, M::WereChange { .. } | M::RemainBeast),
            Some(P::Items(q)) => matches!(q.ask, ItemsAsk::ContinueEating),
            Some(P::Position(q)) => q.purpose == PositionPurpose::Travel,
            Some(P::Ask(q)) => match &q.then {
                Then::BreakWand { .. }
                | Then::DropAuto { .. }
                | Then::DropCorpse { .. }
                | Then::GlovesOff { .. }
                | Then::Explore
                | Then::Die { .. }
                | Then::Repeated { .. } => true,
                // C: pray.c dopray suppresses this response with the one before it
                Then::Debug(DebugAsk::ForceGods) => self.paranoid(PARANOID_PRAY),
                _ => false,
            },
            _ => false,
        }
    }

    /// The question is C's `yn_function`, `getdir` or `getobj`, whose key `^A` gives again;
    /// a menu, `getlin` and `getpos` ask the player.
    // C: cmd.c yn_function, getdir; invent.c getobj; getpos.c getpos (`iflags.remember_getpos`)
    pub(crate) fn asks_a_recorded_key(&self) -> bool {
        let kind = self.pending_question().map(|q| q.kind);
        match kind {
            Some(QuestionKind::Menu | QuestionKind::Position) | None => false,
            Some(QuestionKind::Text) => {
                (self.pending.as_ref()).is_some_and(PendingQuestion::one_key)
            }
            Some(_) => !self.asks_beside_the_queue(),
        }
    }

    /// What a client asks before it gives the engine the command, `^A` asks here. `action`
    /// comes back if nothing is to be asked; else the answer goes on with it.
    // not modelled: C asks for the text of an engraving after "Do you want to add", and its
    // `getlin` takes the key recorded for that as the text (owner: R1's gaps)
    // C: pray.c dopray; cmd.c dotravel; engrave.c doengrave; do_name.c do_oname, docall
    pub(crate) fn asked_anew(
        &mut self,
        action: ActionAst,
        events: &mut Vec<GameEvent>,
    ) -> Option<ActionAst> {
        use ActionAst as A;
        let plain = match &action {
            A::Request(inner) => inner,
            action => action,
        };
        let carried = |w: &Self, item: usize| w.invent().get(item).copied();
        let prompt = match *plain {
            A::Pray if self.paranoid(PARANOID_PRAY) => {
                let sure = Messages::pray_confirm(self.locale);
                let then = Then::Repeated { action };
                self.paranoid_query(self.paranoid(PARANOID_CONFIRM), sure, then);
                return None;
            }
            // under `m` the engine asks with a menu of its own
            A::Travel(_) if !matches!(action, A::Request(_)) => {
                self.ask_travel_goal(events);
                return None;
            }
            A::Engrave { .. } | A::EngraveWith { .. } if self.check_capacity(events) => {
                return None;
            }
            A::Engrave { .. } => self.engrave_prompt(None),
            A::EngraveWith { item_index, .. } => self.engrave_prompt(carried(self, item_index)),
            A::NameItem { item, .. } => match self.do_oname_prompt(carried(self, item)?) {
                Ok(prompt) => prompt,
                Err(refusal) => {
                    say(events, &refusal);
                    return None;
                }
            },
            A::CallType { item, .. } => match self.docall_prompt(carried(self, item)?) {
                Some(prompt) => prompt,
                None => return Some(action), // which says why
            },
            _ => return Some(action),
        };
        self.ask(prompt, AskForm::Line, Then::Repeated { action });
        None
    }

    // C: cmd.c dotravel
    fn ask_travel_goal(&mut self, events: &mut Vec<GameEvent>) {
        let prompt = Messages::travel_prompt(self.locale).to_string();
        say(events, &prompt);
        let (x, y) = self.move_ctx.travelcc;
        let cached = usize::try_from(x).ok().zip(usize::try_from(y).ok());
        let from = cached.filter(|cc| *cc != (0, 0));
        self.pending = Some(PendingQuestion::Position(PositionQuestion {
            prompt,
            purpose: PositionPurpose::Travel,
            from: from.map_or(self.hero_coord(), |(x, y)| Coord::new_unchecked(x, y)),
            spent: 0,
            floats_down: false,
        }));
    }

    /// The square of a repeated `_`: she travels there.
    // C: part of cmd.c dotravel
    pub(super) fn travel_goal_told(&mut self, at: Coord) {
        self.set_travel_goal(at);
        self.moveloop.queue.run_next(ActionAst::Retravel);
    }

    /// The answer that a repeated command waited for.
    pub(super) fn repeated_answered(&mut self, action: ActionAst, said: Said) {
        let action = match action {
            ActionAst::Pray => (said == Said::Yes).then_some(action),
            ActionAst::Request(inner) => {
                with_line(*inner, said).map(|inner| ActionAst::Request(Box::new(inner)))
            }
            action => with_line(action, said),
        };
        if let Some(action) = action {
            self.moveloop.queue.run_next(action);
        }
    }
}

/// `action` as the queue of `^A` keeps it, without what C asks again.
pub(crate) fn unasked(mut action: ActionAst) -> ActionAst {
    if let Some(line) = typed_line(&mut action) {
        line.clear();
    }
    match action {
        ActionAst::DropSome { .. } => ActionAst::DropTypes,
        ActionAst::PickUpSome { .. } => ActionAst::PickUp,
        ActionAst::Glance(_) => ActionAst::Glance(None),
        ActionAst::CastAt { spell_index, .. } => ActionAst::CastAsk(spell_index),
        action => action,
    }
}
