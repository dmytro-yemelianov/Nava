//! The loop of automatic pickup (C `pickup.c pickup` with `autopickup`): what is left
//! of it, and of the step it is part of, while the burden question waits.

use nethacked_arena::ItemId;
use serde::{Deserialize, Serialize};

use super::Pickup;
use crate::events::GameEvent;
use crate::mtrap::mintrapflags::TOOKPLUNGE;
use crate::question::{CallQuestion, LiftQuestion, PendingQuestion};
use crate::world::SimulationWorld;

/// What the caller of `pickup(1)` has left to do after it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AfterPickup {
    Nothing,
    /// `spoteffects`: the trap, then the thin ice and the monster at her place.
    Trap {
        trapflag: u32,
    },
    /// `spoteffects`: the thin ice and the monster, as a pit's pickup comes after its trap.
    Ice,
    /// `dodown` out of hiding: the trap she plunges into.
    Plunge,
    /// `digactualhole`: the shopkeeper's door that she ruined.
    Ruin,
}

/// The state of an automatic pickup.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct AutoRun {
    /// C `n_picked > 0`.
    pub picked: bool,
    pub after: AfterPickup,
    /// The energy of the step that a question of the pickup holds.
    #[serde(default)]
    pub spent: u32,
}

impl SimulationWorld {
    /// Picks up what `autopick` chose, each with its count, and goes on with
    /// `after`. No move is taken.
    // C: pickup.c pickup
    pub fn auto_pickup(
        &mut self,
        picks: Vec<(ItemId, u32)>,
        after: AfterPickup,
        events: &mut Vec<GameEvent>,
    ) {
        let (picked, spent) = (false, 0);
        self.autopick_out(
            picks,
            AutoRun {
                picked,
                after,
                spent,
            },
            events,
        );
    }

    /// The loop from where it stands, then C's end of `pickup`.
    // C: pickup.c pickup
    pub(crate) fn autopick_out(
        &mut self,
        picks: Vec<(ItemId, u32)>,
        mut run: AutoRun,
        events: &mut Vec<GameEvent>,
    ) {
        let mut picks = picks.into_iter();
        while let Some((obj, count)) = picks.next() {
            match self.pickup_object(obj, count, false, events) {
                Pickup::Nothing => {}
                Pickup::Taken => run.picked = true,
                Pickup::Stop => break,
                Pickup::Asked => {
                    if let Some(PendingQuestion::Lift(q)) = &mut self.pending {
                        (q.rest, q.auto) = (picks.collect(), Some(run));
                    }
                    return;
                }
            }
            // the type of what turned to dust is asked about before the next
            if let Some(PendingQuestion::Call(q)) = &mut self.pending {
                (q.rest, q.auto) = (Some(picks.collect()), Some(run));
                return;
            }
        }
        if !self.plight.uswallow {
            self.hides_under_what_is_left(events);
            self.check_here(run.picked, events);
        }
        self.pickup_encumbrance = 0;
        self.scheduler.hero_act(run.spent);
        self.after_pickup(run.after, events);
    }

    /// The rest of the pickup's caller.
    // C: hack.c spoteffects; do.c dodown; dig.c digactualhole
    pub(crate) fn after_pickup(&mut self, after: AfterPickup, events: &mut Vec<GameEvent>) {
        let here = self.hero_coord();
        match after {
            AfterPickup::Nothing => {}
            AfterPickup::Trap { trapflag } => self.spot_rest(Some(trapflag), events),
            AfterPickup::Ice => self.spot_rest(None, events),
            AfterPickup::Plunge if self.level.traps.contains_key(&here) => {
                self.dotrap(here, TOOKPLUNGE, events);
            }
            AfterPickup::Plunge => {}
            AfterPickup::Ruin => self.pay_for_damage("ruin", false, events),
        }
    }

    /// The automatic pickup whose question waits, if one does.
    pub(crate) fn waiting_autopick(&mut self) -> Option<&mut AutoRun> {
        match &mut self.pending {
            Some(PendingQuestion::Lift(LiftQuestion { auto, .. }))
            | Some(PendingQuestion::Call(CallQuestion { auto, .. })) => auto.as_mut(),
            _ => None,
        }
    }
}
