//! The tips the game gives once (C hack.c handle_tip).

use crate::events::GameEvent;
use crate::question::{ItemsAsk, MagicAsk, PendingQuestion, PositionPurpose};
use crate::world::{say, SimulationWorld};
use nethacked_i18n::Messages;

pub use nethacked_i18n::{GetposGoal, Tip};

impl SimulationWorld {
    /// C `handle_tip(tip)`: the tip, unless the option `tips` is off or it was
    /// given before; whether it was given now.
    // C: hack.c handle_tip
    pub(crate) fn handle_tip(&mut self, tip: Tip, events: &mut Vec<GameEvent>) -> bool {
        let due = self.take_tip(tip);
        if due {
            say(events, Messages::tip(tip, self.locale));
        }
        due
    }

    /// The window of C's `getpos` tip, the first time a cursor opens.
    // C: getpos.c getpos; dat/nhcore.lua show_getpos_tip
    pub fn getpos_tip(&mut self) -> Option<Vec<String>> {
        let due = self.take_tip(Tip::Getpos);
        let text = due.then(|| Messages::tip(Tip::Getpos, self.locale));
        text.map(|t| t.lines().map(String::from).collect())
    }

    /// The `getpos` goal of the question asked; `None` when its line is the goal's own.
    // C: teleport.c scrolltele; pager.c do_look; apply.c jump, use_pole, use_grapple
    pub fn asked_goal(&self) -> Option<GetposGoal> {
        use GetposGoal as G;
        match self.pending.as_ref()? {
            PendingQuestion::Position(q) => match q.purpose {
                PositionPurpose::Look { .. } => Some(G::Location),
                PositionPurpose::Click | PositionPurpose::NameMonster => None,
                PositionPurpose::Travel => Some(G::Destination),
                PositionPurpose::PayWhom { .. } => Some(G::Creditor),
                _ => Some(G::Position),
            },
            PendingQuestion::Magic(q) => matches!(
                q.ask,
                MagicAsk::JumpWhere { .. }
                    | MagicAsk::CastWhere { .. }
                    | MagicAsk::CloudWhere { .. }
            )
            .then_some(G::Position),
            PendingQuestion::Items(q) => match q.ask {
                ItemsAsk::ExplodeWhere { .. } => Some(G::Position),
                ItemsAsk::PoleWhere { .. } | ItemsAsk::GrappleWhere { .. } => Some(G::Spot),
                _ => None,
            },
            _ => None,
        }
    }

    /// The cursor of the pending question stays for a key that means nothing (C `getpos`'s
    /// `force`); `/` and a look about the map end with it.
    // C: getpos.c getpos; its callers in apply.c, read.c, spell.c, teleport.c, shk.c, cmd.c;
    // pager.c do_look (`quick`); detect.c browse_map
    pub fn asked_by_force(&self) -> bool {
        match self.pending.as_ref() {
            Some(PendingQuestion::Position(q)) => {
                use PositionPurpose as P;
                !matches!(q.purpose, P::Look { quick: false } | P::NameMonster)
            }
            _ => self.browsed().is_none(),
        }
    }

    fn take_tip(&mut self, tip: Tip) -> bool {
        let due = self.options.tips && self.move_ctx.tips & bit(tip) == 0;
        if due {
            self.no_tip_of(tip);
        }
        due
    }

    /// The player knows of it: the tip is not given any more.
    // C: `svc.context.tips |= (1 << tip)`
    pub(crate) fn no_tip_of(&mut self, tip: Tip) {
        self.move_ctx.tips |= bit(tip);
    }
}

/// `1 << tip` of context.h's `enum tips`.
fn bit(tip: Tip) -> u32 {
    1 << tip as u32
}
