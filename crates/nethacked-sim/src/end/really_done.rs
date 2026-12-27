//! C end.c `really_done`: the score and the record of the end.

use crate::ball::OVERRIDE_RESTRICTION;
use crate::gods::{A_CURRENT, A_ORIGINAL};
use crate::world::{KillerFormat, SimulationWorld};
use crate::GameEvent;

use super::{EndHow, GameEnd, Killer};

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
    /// The time she played is counted; one who quits with no hit points left
    /// has died.
    // C: part of `really_done` (end.c)
    fn settle_the_end(&mut self, how: &mut EndHow, killer: &mut Killer) {
        let history = &mut self.progress.history;
        history.urealtime = history.urealtime.settled(self.clock.now);
        if *how == EndHow::Quit {
            killer.format = KillerFormat::NoKillerPrefix;
            if self
                .arena
                .actors
                .get(self.player_id)
                .is_some_and(|p| p.hp == 0)
            {
                *how = EndHow::Died;
                self.ending.umortality += 1;
                killer.name = CHARONS_BOAT.into();
            }
        }
    }

    /// C `really_done` (end.c): the quit and escape killer formats, the
    /// score and the end record.
    // not modelled: the achievements of an end, `record_achievement` of a
    // blind game, of one without armor and of an ascension (M8c)
    // not modelled: bones (M8): the pets kept by `keepdogs` (end.c:1298),
    // the hero's grave (`make_grave`) and corpse of `mk_named_object` (end.c:1313) and
    // `savebones` (end.c:1365), and the call of `finish_paybill` for what
    // `paybill` took (end.c:1302, only before bones); the end pages (M8): the pets with their `mon_nam`
    // (end.c:1456) and the valuables, each a `mksobj` named with its
    // `currency` and freed by `obfree` (end.c:1501-1512)
    // C: end.c really_done
    pub(super) fn really_done(
        &mut self,
        mut how: EndHow,
        mut killer: Killer,
        ev: &mut Vec<GameEvent>,
    ) {
        self.settle_the_end(&mut how, &mut killer);
        if matches!(how, EndHow::Escaped | EndHow::Panicked) {
            killer.format = KillerFormat::NoKillerPrefix;
        }
        self.fixup_death(how);
        if how != EndHow::Panicked {
            // not modelled: done_stopprint, the player's escape from the
            // end's lines (M8): `silently` is FALSE
            let silently = false;
            // these affect score and/or bones, but avoid them during panic
            let croaked = if how == EndHow::Escaped {
                -1
            } else {
                i32::from(how != EndHow::Quit)
            };
            let _taken = self.paybill(croaked, silently, ev);
            self.paygd(silently, ev);
            self.clearpriests();
        }
        // not modelled: can_make_bones and its draw, the corpse and savebones
        // (M8), where v1-choke and v1-lava-die stop; C leaves the object on
        // its way if it makes none
        if how < EndHow::Genocided && self.launch_in_progress() {
            self.force_launch_placement(ev);
        }
        // swallowed or between levels, they were off the map
        self.lift_covet_and_placebc(OVERRIDE_RESTRICTION, ev);
        let deepest = self.deepest_level();
        let umoney = i64::from(self.player_gold) + self.hidden_gold(true);
        let gain = umoney - i64::from(self.ending.umoney0);
        let own_god =
            crate::peace::alignment_type(self.hero_alignment()) == self.ualignbase_original();
        let bases = &self.gods.ualignbase;
        let convert = bases[A_CURRENT] != bases[A_ORIGINAL];
        let how_god = (how, own_god, convert);
        let score = final_score(self.progress.urexp, gain, how_god, deepest);
        self.progress.urexp = score;
        self.ending.game = Some(GameEnd {
            how,
            killer,
            turn: self.scheduler.turn,
            depth: self.cur_depth(),
            deepest,
            maxlvl: self.dungeon.deepest_lev_reached(true),
            score,
            done_money: umoney,
        });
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
