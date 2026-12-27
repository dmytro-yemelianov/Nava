//! C end.c `really_done` in two halves, its steps as named functions in C's order.
//!
//! The first half runs at the death: what the disclosure, the dump and the tombstone
//! show. The second half runs once, after the last answer to the disclosure, on a copy
//! of the world, whose random stream, lines and score are carried back: the world stays as
//! it was before the grave and the bones. A host that asks the disclosure's questions says
//! so with [`SimulationWorld::set_end_waits`] and calls [`SimulationWorld::finish_end`];
//! any other host gets both halves at once, as with `disclose:none`.

use nethacked_data::achievements::{ACH_BLND, ACH_NUDE, ACH_UWIN};
use nethacked_i18n::Messages;

use crate::gods::{A_CURRENT, A_ORIGINAL};
use crate::world::{say, KillerFormat, SimulationWorld};
use crate::GameEvent;

use super::{EndHow, GameEnd, Killer, PendingEnd};

/// C `really_done` killer of a quit at 0 HP.
const CHARONS_BOAT: &str = "quit while already on Charon's boat";

/// C `really_done`'s score (end.c): `u.urexp` plus the gold gained (less a
/// tenth for a death), 50 per level below the first and 1000 per level below
/// 20 (at most 10), doubled for one who ascended to her `own_god`, the original one, but only
/// half as much more for a `convert` whom a helm brought back to it.
fn final_score(
    urexp: i64,
    gold_gain: i64,
    (how, own_god, convert): (EndHow, bool, bool),
    deepest: i32,
) -> i64 {
    let mut tmp = gold_gain.max(0);
    if how < EndHow::Panicked {
        tmp -= tmp / 10;
    }
    let deepest = i64::from(deepest);
    tmp += 50 * (deepest - 1);
    if deepest > 20 {
        tmp += 1000 * if deepest > 30 { 10 } else { deepest - 20 };
    }
    let urexp = urexp.saturating_add(tmp);
    if how == EndHow::Ascended && own_god {
        urexp.saturating_add(if convert { urexp / 2 } else { urexp })
    } else {
        urexp
    }
}

impl SimulationWorld {
    /// The host asks the disclosure's questions, so the end waits for
    /// [`Self::finish_end`]. Not saved: the host says it for each world.
    pub fn set_end_waits(&mut self, waits: bool) {
        self.host.end_waits = waits;
    }

    /// Whether the game has ended and the second half has run.
    pub fn end_is_over(&self) -> bool {
        self.ending.game.is_some() && self.ending.pending.is_none()
    }

    /// The second half of `really_done`, once; nothing when it is not waiting. `stopped`
    /// is C's `done_stopprint`: an answer ended the disclosure.
    // C: end.c really_done, after disclose
    pub fn finish_end(&mut self, stopped: bool) -> Vec<GameEvent> {
        let mut events = Vec::new();
        self.on_a_copy(stopped, &mut events);
        self.record_events(&events);
        events
    }

    /// The second half on a copy, its events not yet recorded.
    fn on_a_copy(&mut self, stopped: bool, events: &mut Vec<GameEvent>) {
        let Some(pending) = self.ending.pending.take() else {
            return;
        };
        let mut after = self.clone();
        after.second_half(pending, stopped, events);
        self.carry_back(after);
    }

    /// What the second half, on its copy, changes in the game: the random stream, the
    /// score and the end record, and the bones kept.
    fn carry_back(&mut self, after: SimulationWorld) {
        self.rng = after.rng;
        self.display = after.display;
        #[cfg(feature = "oracle")]
        {
            self.replay = after.replay;
        }
        self.progress.urexp = after.progress.urexp;
        self.ending.game = after.ending.game;
        self.host.bones = after.host.bones;
        self.host.scores = after.host.scores;
    }

    /// C `really_done` (end.c) up to the disclosure.
    // C: end.c really_done
    pub(super) fn really_done(
        &mut self,
        mut how: EndHow,
        mut killer: Killer,
        ev: &mut Vec<GameEvent>,
    ) {
        // C `program_state.gameover = 1`
        self.ending.game = Some(GameEnd::now(self, how, killer.clone()));
        if how != EndHow::Panicked {
            self.done_object_cleanup(ev);
        }
        self.end_time();
        self.end_achievements(how);
        // a death on the first move: life's not fair
        if self.scheduler.turn <= 1 && how < EndHow::Panicked {
            let currency = self.currency(200);
            say(ev, &Messages::do_not_pass_go(&currency, self.locale));
        }
        let bones_ok =
            how < EndHow::Genocided && self.ending.outside.is_none() && self.can_make_bones();
        if bones_ok && self.launch_in_progress() {
            self.force_launch_placement(ev);
        }
        self.end_ugrave_arise(how);
        self.end_killer_format(&mut how, &mut killer);
        self.fixup_death(how);
        let taken = self.end_shopkeepers(how, ev);
        // identifies the pack and resolves the cat (not after a panic)
        let cat = self.identify_at_end(how, ev);
        let (score, done_money) = self.end_score(how);
        self.ending.game = Some(GameEnd {
            deepest: self.deepest_level(),
            maxlvl: self.dungeon.deepest_lev_reached(true),
            score,
            done_money,
            endtime: self.clock.now,
            taken,
            cat,
            ..GameEnd::now(self, how, killer)
        });
        self.ending.pending = Some(PendingEnd { bones_ok });
        if !self.host.end_waits {
            // the caller records them with the step's
            self.on_a_copy(false, ev);
        }
    }

    /// The last achievements: a blind and a bare game count only with some progress made,
    /// and the ascension comes last.
    // C: end.c really_done
    fn end_achievements(&mut self, how: EndHow) {
        let history = &self.progress.history;
        let born = history.roleplay;
        if !history.uachieved.is_empty() || !self.is_beginner() {
            if born.blind {
                self.record_achievement(ACH_BLND as i8);
            }
            if born.nudist {
                self.record_achievement(ACH_NUDE as i8);
            }
        }
        if how == EndHow::Ascended {
            self.record_achievement(ACH_UWIN as i8);
        }
    }

    /// The time she played is counted.
    // C: end.c really_done, `urealtime`
    fn end_time(&mut self) {
        let history = &mut self.progress.history;
        history.urealtime = history.urealtime.settled(self.clock.now);
    }

    /// The killer format of a quit and an escape; one who quits with no hit points left
    /// has died.
    // C: end.c really_done
    fn end_killer_format(&mut self, how: &mut EndHow, killer: &mut Killer) {
        let dead = self
            .arena
            .actors
            .get(self.player_id)
            .is_some_and(|p| p.hp == 0);
        if *how == EndHow::Quit {
            killer.format = KillerFormat::NoKillerPrefix;
            if dead {
                *how = EndHow::Died;
                self.ending.umortality += 1;
                killer.name = CHARONS_BOAT.into();
            }
        }
        if matches!(how, EndHow::Escaped | EndHow::Panicked) {
            killer.format = KillerFormat::NoKillerPrefix;
        }
    }

    /// `paybill`, `paygd` and `clearpriests`; whether a shopkeeper took her things.
    // C: end.c really_done
    fn end_shopkeepers(&mut self, how: EndHow, ev: &mut Vec<GameEvent>) -> bool {
        if how == EndHow::Panicked {
            return false;
        }
        // decided: C is silent here only after a signal or a hangup: the engine has neither
        let silently = false;
        let croaked = if how == EndHow::Escaped {
            -1
        } else {
            i32::from(how != EndHow::Quit)
        };
        let taken = self.paybill(croaked, silently, ev);
        self.paygd(silently, ev);
        self.clearpriests();
        taken
    }

    /// Her gold with what her containers hold, and the points from `u.urexp` with it and
    /// the depth: C's score before the bones.
    // C: end.c really_done, "calculate score, before creating bones"
    pub(super) fn end_score(&self, how: EndHow) -> (i64, i64) {
        let umoney = i64::from(self.player_gold) + self.hidden_gold(true);
        let gain = umoney - i64::from(self.ending.umoney0);
        let own_god =
            crate::peace::alignment_type(self.hero_alignment()) == self.ualignbase_original();
        let bases = &self.gods.ualignbase;
        let convert = bases[A_CURRENT] != bases[A_ORIGINAL];
        let how_god = (how, own_god, convert);
        let score = final_score(self.progress.urexp, gain, how_god, self.deepest_level());
        (score, umoney)
    }
}

#[cfg(test)]
mod tests {
    use super::{final_score, EndHow};

    // C: end.c really_done: `(u.ualignbase[A_CURRENT] == u.ualignbase[A_ORIGINAL])`
    #[test]
    fn a_convert_ascends_with_half_the_bonus() {
        let score = |own, convert| final_score(1000, 0, (EndHow::Ascended, own, convert), 1);
        assert_eq!(score(true, false), 2000);
        assert_eq!(score(true, true), 1500);
        assert_eq!(score(false, true), 1000);
    }
}
