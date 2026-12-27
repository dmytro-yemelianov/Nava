//! The loop of automatic pickup (C `pickup.c pickup` with `autopickup`): what is left
//! of it, and of the step it is part of, while the burden question waits.

use nethacked_arena::ItemId;
use serde::{Deserialize, Serialize};

use super::Pickup;
use crate::events::GameEvent;
use crate::question::PendingQuestion;
use crate::world::SimulationWorld;

/// What `spoteffects` has left to do after the pickup.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AfterPickup {
    /// Not inside `spoteffects`.
    Nothing,
    /// The trap, then the thin ice and the monster at her place.
    Trap { trapflag: u32 },
    /// The thin ice and the monster: a pit's pickup comes after its trap.
    Ice,
}

/// The state of an automatic pickup.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct AutoRun {
    /// C `n_picked > 0`.
    pub picked: bool,
    pub after: AfterPickup,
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
        let picked = false;
        self.autopick_out(picks, AutoRun { picked, after }, events);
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
        }
        if !self.plight.uswallow {
            self.hides_under_what_is_left(events);
            self.check_here(run.picked, events);
        }
        self.pickup_encumbrance = 0;
        self.encumber_msg(events);
        self.after_pickup(run.after, events);
    }

    /// The rest of `spoteffects`.
    // C: hack.c spoteffects
    fn after_pickup(&mut self, after: AfterPickup, events: &mut Vec<GameEvent>) {
        let trapflag = match after {
            AfterPickup::Nothing => return,
            AfterPickup::Trap { trapflag } => Some(trapflag),
            AfterPickup::Ice => None,
        };
        self.spot_rest(trapflag, events);
    }
}
