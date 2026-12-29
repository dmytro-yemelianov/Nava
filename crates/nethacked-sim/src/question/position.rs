//! C `getpos` (getpos.c): the question for a square. The cursor loop is the
//! interface's; the engine asks with C's prompt and the caller checks the
//! square it gets.

use nethacked_arena::ItemId;
use nethacked_core::{energy::NORMAL_SPEED, Reply};
use nethacked_types::Coord;
use serde::{Deserialize, Serialize};

use super::{PendingQuestion, QuestionKind, QuestionView};
use crate::events::GameEvent;
use crate::mkmap::BridgeMove;
use crate::turn_rest::LandsRest;
use crate::world::{say, SimulationWorld};

/// Who asked for the square.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PositionPurpose {
    /// teleport.c `tele` with teleport control.
    Teleport,
    /// teleport.c `dotele` without a trap: hunger follows the teleport.
    TeleportAtWill,
    /// `dotele` of a drowning hero (trap.c `drown`): if she is still in the
    /// water after it, the rest of `drown` follows. `by_trap`: without the hunger.
    TeleportDrowning { by_trap: bool },
    /// spell.c `cursed_book` of a book too hard for her: the rest of `study_book` follows.
    TeleportByBook(ItemId),
    /// The same, of a cursed book she has just learned from.
    TeleportByLearnedBook(ItemId),
    /// `tele` of the throne at this place (sit.c `throne_sit_effect`): it may
    /// vanish after the teleport.
    TeleportFromThrone(Coord),
    /// `dotele` by a teleportation trap: at will, but without the hunger.
    TeleportByTrap,
    /// `;` (`quick`) or `/` (pager.c `do_look`).
    Look { quick: bool },
    /// cmd.c `getdir` with `_`: a click on a far square for `#therecmdmenu`.
    Click,
    /// shk.c `dopay`, "Pay whom?"; `one_by_one`: with `m` before it.
    PayWhom { one_by_one: bool },
    /// cmd.c `dotravel` of a repeated `_`.
    Travel,
    /// do_name.c `do_mgivenname` of a repeated `#name`.
    NameMonster,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PositionQuestion {
    /// C's line before `getpos`.
    pub prompt: String,
    pub purpose: PositionPurpose,
    /// Where the cursor starts (`getpos`'s `cc` on entry).
    pub from: Coord,
    /// Energy the command spent before it asked.
    #[serde(default)]
    pub spent: u32,
    /// What called the `drown` that asks, and goes on after it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after_drown: Option<AfterDrown>,
}

/// The C function that waits while its `drown` asks, with what it keeps.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AfterDrown {
    /// trap.c `float_down`: the square of the trap she meets, when her ball lies in one.
    Lands { trap: Option<Coord> },
    /// dbridge.c `close_drawbridge` or `open_drawbridge`.
    Bridge(BridgeMove),
}

impl PositionQuestion {
    pub(super) fn view(&self) -> QuestionView {
        QuestionView {
            text: self.prompt.clone(),
            kind: QuestionKind::Position,
            rows: Vec::new(),
            heads: Vec::new(),
            default: None,
            browse: None,
            ticked: None,
        }
    }
}

impl SimulationWorld {
    /// A square, or Escape, ends the question.
    // C: teleport.c scrolltele, dotele; pager.c do_look
    pub(super) fn answer_position(&mut self, reply: Reply) -> Vec<GameEvent> {
        let mut events = Vec::new();
        let Some(PendingQuestion::Position(q)) = self.pending.take() else {
            return events;
        };
        if let (PositionPurpose::Look { quick }, Reply::Position(at)) = (q.purpose, &reply) {
            self.look_at_picked(*at, quick, &mut events);
            return events;
        }
        if let (PositionPurpose::PayWhom { one_by_one }, Reply::Position(_) | Reply::Quit) =
            (q.purpose, &reply)
        {
            let at = match reply {
                Reply::Position(at) => Some(at),
                _ => None,
            };
            self.whom_answered(at, one_by_one, &mut events);
            return events;
        }
        if q.purpose == PositionPurpose::Click && reply != Reply::Quit {
            self.there_clicked(reply, &mut events);
            return events;
        }
        match reply {
            Reply::Position(c) if q.purpose == PositionPurpose::Travel => {
                self.travel_goal_told(c);
            }
            Reply::Position(c) if q.purpose == PositionPurpose::NameMonster => {
                self.ask_monster_name(c, &mut events);
            }
            Reply::Position(c) => self.scrolltele_to(c, &mut events),
            Reply::Quit => {} // abort
            _ => {
                say(&mut events, &q.prompt);
                self.pending = Some(PendingQuestion::Position(q));
                return events;
            }
        }
        self.after_the_place(q.purpose, &mut events);
        match q.after_drown.filter(|_| self.ending.game.is_none()) {
            Some(AfterDrown::Lands { trap }) => {
                self.moveloop.lands_rest = Some(LandsRest { ball_trap: trap });
                self.landing_goes_on(&mut events);
            }
            Some(AfterDrown::Bridge(rest)) => self.bridge_goes_on(rest, &mut events),
            None => {}
        }
        self.scheduler.hero_act(q.spent);
        events
    }

    /// What follows the teleport she was asked about, wherever it took her.
    // C: teleport.c dotele; sit.c throne_sit_effect; trap.c drown
    pub(super) fn after_the_place(
        &mut self,
        purpose: PositionPurpose,
        events: &mut Vec<GameEvent>,
    ) {
        use PositionPurpose as P;
        let drowning = matches!(purpose, P::TeleportDrowning { .. });
        let at_will = matches!(
            purpose,
            P::TeleportAtWill | P::TeleportDrowning { by_trap: false }
        );
        let by_trap = matches!(
            purpose,
            P::TeleportByTrap | P::TeleportDrowning { by_trap: true }
        );
        if (at_will || by_trap) && self.ending.game.is_none() {
            let _ = self.next_to_u(events); // her leashed pets come too
        }
        if at_will && self.ending.game.is_none() {
            self.more_hungry(100, events);
        }
        if let PositionPurpose::TeleportFromThrone(at) = purpose {
            self.throne_may_vanish(at, events);
            self.scheduler.hero_act(NORMAL_SPEED); // dosit's ECMD_TIME, which it left to the answer
        }
        if let P::TeleportByBook(book) = purpose {
            self.book_too_hard_after(book, false, events);
        }
        if let (P::TeleportByLearnedBook(book), None) = (purpose, &self.ending.game) {
            self.book_is_learned(book, events);
        }
        if drowning && self.ending.game.is_none() && self.is_pool(self.hero_coord()) {
            self.drown_after_teleport(events);
        }
    }
}
