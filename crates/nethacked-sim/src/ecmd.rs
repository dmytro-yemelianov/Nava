//! How a command ends besides its time: C's `ECMD_FAIL` and `ECMD_CANCEL`, after which `^A`
//! has nothing to repeat and a count stops; and C's repeat count itself, `gm.multi`.

use nethacked_core::{ActionAst, Reply};
use serde::{Deserialize, Serialize};

use crate::cmdq::{Canned, Cq, Queued};
use crate::question::{Aim, ItemsAsk, MagicAsk, PendingQuestion, PositionPurpose, Then, TipStage};
use crate::world::SimulationWorld;

/// A command as it was typed: the engine's, or one that only its frontend knows, in the
/// frontend's words.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Typed {
    Action(ActionAst),
    Client(String),
}

/// C `gc.cmd_key` while `gm.multi` has repeats left.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Counted {
    command: Typed,
    /// The turn and her energy when it began: C's `ECMD_TIME` is that they are others.
    began: (u64, u32),
}

impl PendingQuestion {
    /// C ends the command with `ECMD_CANCEL` or `ECMD_FAIL` when Escape answers it. After
    /// the others it says `ECMD_OK` or `ECMD_TIME`.
    // C: getobj, getdir and getpos in the commands that ask with them
    fn escape_cancels(&self) -> bool {
        use {ItemsAsk as I, MagicAsk as M, PendingQuestion as P, PositionPurpose as W};
        match self {
            P::Direction(q) => match q.aim {
                Aim::Queued => !matches!(q.waiting, Some(ActionAst::ZapSelectedWand { .. })),
                aim => aim.cancels(),
            },
            P::Magic(q) => matches!(
                q.ask,
                M::MirrorDirection { .. } | M::JumpWhere { casting: None, .. }
            ),
            P::Items(q) => matches!(
                q.ask,
                I::GreaseWhat { .. }
                    | I::StoneWhat { .. }
                    | I::JellyWhat { .. }
                    | I::PoleWhere { .. }
                    | I::GrappleWhere { .. }
                    | I::InvokeDirection { .. }
                    | I::InvokeUntrap { .. }
                    | I::InvokeCharge { .. }
                    | I::FloorPick { kit: Some(_) }
            ),
            P::Position(q) => matches!(q.purpose, W::PayWhom { .. } | W::Click | W::Travel),
            P::Tip(q) => matches!(q.stage, TipStage::Which(_) | TipStage::What),
            P::Ask(q) => match &q.then {
                // C: eat.c doeat gives ECMD_OK
                Then::CannedObject { cmd, .. } => *cmd != Canned::Eat,
                Then::ItemActions { action, .. } => matches!(action, Some(ActionAst::Dip { .. })),
                Then::ThereWay | Then::SpellToCast => true,
                _ => false,
            },
            _ => false,
        }
    }
}

impl Aim {
    /// The command that asked ends with `ECMD_CANCEL` when it gets no direction.
    // C: apply.c, dig.c, polyself.c, steed.c: `if (!getdir(...)) return ECMD_CANCEL`
    pub(crate) fn cancels(self) -> bool {
        matches!(
            self,
            Self::Dig
                | Self::Camera
                | Self::Saddle
                | Self::Stethoscope
                | Self::Figurine
                | Self::Whip
                | Self::Breath
                | Self::Spit
        )
    }
}

impl SimulationWorld {
    /// C's command returns `ECMD_FAIL` or `ECMD_CANCEL`: [`Self::command_ends`] forgets it.
    /// The time it takes, if any, is told apart from this (`ECMD_TIME | ECMD_CANCEL`).
    // C: cmd.c rhack
    pub(crate) fn command_failed(&mut self) {
        self.moveloop.failed = true;
    }

    /// [`Self::command_failed`] if `reply` escapes a question whose command C then cancels.
    // C: cmd.c rhack
    pub(crate) fn escape_fails(&mut self, action: &ActionAst) {
        let escaped = *action == ActionAst::Answer(Reply::Quit);
        if escaped && (self.pending.as_ref()).is_some_and(PendingQuestion::escape_cancels) {
            self.command_failed();
        }
    }

    /// The end of a step: a command that failed leaves nothing to be done or repeated.
    // C: part of cmd.c rhack
    pub(crate) fn command_ends(&mut self) {
        if std::mem::take(&mut self.moveloop.failed) {
            self.forget_command();
        }
    }

    /// A command failed that a frontend ends itself, when a prompt of its own is escaped or it
    /// refuses the command where C returns `ECMD_FAIL` or `ECMD_CANCEL`: neither `^A` nor a
    /// count has it any more.
    // C: cmd.c reset_cmd_vars
    pub fn forget_command(&mut self) {
        self.moveloop.queue.clear_both();
        self.moveloop.multi = 0;
        self.moveloop.counted = None;
    }

    /// `command`, which only the frontend has, is what `^A` repeats; to be called where C's
    /// `rhack` runs the command, before it asks or shows anything. A step it gives to the engine
    /// is recorded in its place, with its answers.
    // C: part of cmd.c rhack
    pub fn record_client(&mut self, command: String) {
        self.cmdq_clear(Cq::Repeat);
        self.cmdq_add(Cq::Repeat, Queued::Client(command));
    }

    /// The command of [`Self::record_client`] if it is the one `^A` repeats: the frontend runs
    /// it, and does not give [`ActionAst::Repeat`] to the engine.
    // C: cmd.c do_repeat
    pub fn repeated_client(&self) -> Option<&str> {
        match self.moveloop.queue.peek(Cq::Repeat) {
            Some(Queued::Client(command)) => Some(command),
            _ => None,
        }
    }

    /// The engine's own command that `^A` repeats.
    // C: cmd.c do_repeat
    pub fn repeated_action(&self) -> Option<&ActionAst> {
        match self.moveloop.queue.peek(Cq::Repeat) {
            Some(Queued::Again(action, _)) => Some(action),
            _ => None,
        }
    }

    /// `command` is about to run and `count` was typed before it; 0: none was.
    // C: cmd.c parse
    pub fn count_command(&mut self, command: Typed, count: u32) {
        self.moveloop.multi = count;
        self.moveloop.counted = (count > 1).then(|| Counted {
            command,
            began: self.command_clock(),
        });
    }

    /// The command that the rest of its count runs once more, to be asked for after each step:
    /// it asks its questions anew. `None` while a question waits, with which the rest waits,
    /// and when the count is over: used up, interrupted, or the command took no time.
    // C: allmain.c moveloop_core, cmd.c rhack
    pub fn counted_again(&mut self) -> Option<Typed> {
        if self.pending.is_some() {
            return None;
        }
        let now = self.command_clock();
        let goes_on = self.moveloop.multi > 0 && !self.interrupted() && self.hero_in_play();
        match &mut self.moveloop.counted {
            Some(counted) if goes_on && counted.began != now => {
                counted.began = now;
                Some(counted.command.clone())
            }
            _ => {
                self.moveloop.multi = 0;
                self.moveloop.counted = None;
                None
            }
        }
    }

    /// The turn and her energy: unchanged when a command took no time.
    fn command_clock(&self) -> (u64, u32) {
        (self.scheduler.turn, self.scheduler.hero_energy)
    }
}
