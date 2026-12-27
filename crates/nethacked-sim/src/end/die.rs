//! "Die?", which the explore and the debug mode ask before the end (end.c `done`).

use nethacked_i18n::DebugLine;

use super::{EndHow, GameEnd, Killer};
use crate::events::GameEvent;
use crate::options::PARANOID_DIE;
use crate::question::{AskQuestion, PendingQuestion, Then};
use crate::world::{say, SimulationWorld};

impl SimulationWorld {
    /// Whether "Die?" waits for its answer: until then the game is over for whatever killed
    /// her, so that the rest of its work does not run on a dead hero.
    pub(crate) fn asks_die(&self) -> bool {
        matches!(
            &self.pending,
            Some(PendingQuestion::Ask(AskQuestion {
                then: Then::Die { .. },
                ..
            }))
        )
    }

    /// Asks "Die?" where C does; whether it did.
    // not modelled: the rest of a turn that killed her, which C goes on with when she lives
    // on (M8c)
    // C: part of end.c done
    pub(super) fn done_asks(&mut self, how: EndHow, killer: &Killer) -> bool {
        if !(self.wizard() || self.discover()) || how > EndHow::Genocided {
            return false;
        }
        self.ending.game = Some(GameEnd {
            how,
            killer: killer.clone(),
            turn: self.scheduler.turn,
            depth: self.cur_depth(),
            deepest: 0,
            maxlvl: 0,
            score: 0,
            done_money: 0,
            endtime: None,
            valuables: Vec::new(),
        });
        let then = Then::Die {
            how,
            killer: killer.clone(),
        };
        let prompt = DebugLine::Die.text(self.locale);
        self.paranoid_query(self.paranoid(PARANOID_DIE), prompt, then);
        true
    }

    // C: end.c done
    pub(crate) fn die_answered(
        &mut self,
        how: EndHow,
        killer: Killer,
        yes: bool,
        events: &mut Vec<GameEvent>,
    ) {
        self.ending.game = None;
        if yes {
            self.done_for_good(how, killer, events);
            return;
        }
        let line = DebugLine::DontDie(how == EndHow::Choking);
        say(events, line.text(self.locale));
        self.savelife(how, events);
    }
}
