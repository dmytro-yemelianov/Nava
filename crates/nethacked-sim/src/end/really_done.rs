//! C end.c `really_done` in two halves, its steps as named functions in C's order.
//!
//! The first half runs at the death: what the disclosure, the dump and the tombstone
//! show. The second half runs once, after the last answer to the disclosure, on a copy
//! of the world, whose random stream, lines and score are carried back: the world stays as
//! it was before the grave and the bones. A host that asks the disclosure's questions says
//! so with [`SimulationWorld::set_end_waits`] and calls [`SimulationWorld::finish_end`];
//! any other host gets both halves at once, as with `disclose:none`.

use crate::ball::OVERRIDE_RESTRICTION;
use crate::gods::{A_CURRENT, A_ORIGINAL};
use crate::world::{KillerFormat, SimulationWorld};
use crate::GameEvent;
use nethacked_arena::ItemId;
use nethacked_data::{ItemKindId as K, MonsterSpeciesId as M};
use nethacked_types::{Locale, Tile, BUFSZ};

use super::valuables::EndValuable;
use super::{EndHow, GameEnd, GraveArise, Killer, PendingEnd};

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
    }

    /// C `really_done` (end.c) up to the disclosure.
    // not modelled: the achievements of an end, `record_achievement` of a
    // blind game, of one without armor and of an ascension (card E1)
    // C: end.c really_done
    pub(super) fn really_done(
        &mut self,
        mut how: EndHow,
        mut killer: Killer,
        ev: &mut Vec<GameEvent>,
    ) {
        self.end_object_cleanup();
        self.end_time();
        let bones_ok = how < EndHow::Genocided && self.can_make_bones();
        self.end_forced_launch(bones_ok, ev);
        self.end_ugrave_arise(how);
        self.end_killer_format(&mut how, &mut killer);
        self.fixup_death(how);
        let taken = self.end_shopkeepers(how, ev);
        // swallowed or between levels, they were off the map
        self.lift_covet_and_placebc(OVERRIDE_RESTRICTION, ev);
        // identifies the pack and resolves the cat (not after a panic)
        self.identify_at_end(how);
        let (score, umoney) = self.end_score(how);
        self.ending.game = Some(GameEnd {
            how,
            killer,
            turn: self.scheduler.turn,
            depth: self.cur_depth(),
            deepest: self.deepest_level(),
            maxlvl: self.dungeon.deepest_lev_reached(true),
            score,
            done_money: umoney,
            endtime: self.clock.now,
            valuables: Vec::new(),
        });
        self.ending.pending = Some(PendingEnd { bones_ok, taken });
        if !self.host.end_waits {
            // the caller records them with the step's
            self.on_a_copy(false, ev);
        }
    }

    /// The second half, in C's order. `_stopped` and `_pending` are for E1's and E2's steps.
    fn second_half(&mut self, pending: PendingEnd, stopped: bool, ev: &mut Vec<GameEvent>) {
        let Some(how) = self.ending.game.as_ref().map(|g| g.how) else {
            return;
        };
        self.end_keepdogs(how);
        self.end_finish_paybill(pending, ev);
        let corpse = self.end_grave(how, pending);
        self.end_count_score(how);
        self.end_rising(stopped, ev);
        self.end_savebones(how, pending, corpse, ev);
        if matches!(how, EndHow::Escaped | EndHow::Ascended) {
            self.end_valuables();
        }
        self.end_topten(ev);
    }

    /// The objects on their way are put in their places first: card E1 calls its stub here.
    fn end_object_cleanup(&mut self) {}

    /// The time she played is counted.
    // C: end.c really_done, `urealtime`
    fn end_time(&mut self) {
        let history = &mut self.progress.history;
        history.urealtime = history.urealtime.settled(self.clock.now);
    }

    /// An object on its way lands first (C: only when bones are made).
    // C: end.c really_done, `force_launch_placement`
    fn end_forced_launch(&mut self, bones_ok: bool, ev: &mut Vec<GameEvent>) {
        if bones_ok && self.launch_in_progress() {
            self.force_launch_placement(ev);
        }
    }

    /// C `u.ugrave_arise` by the way of death.
    // C: end.c really_done
    fn end_ugrave_arise(&mut self, how: EndHow) {
        let slime = self.species_index(M::GREEN_SLIME);
        self.ending.ugrave_arise = match how {
            EndHow::Panicked => GraveArise(GraveArise::NON_PM.0 - 3), // no corpse, no grave
            // leave no corpse
            EndHow::Burning | EndHow::Dissolved => GraveArise(GraveArise::NON_PM.0 - 2),
            EndHow::Stoning => GraveArise::LEAVESTATUE,
            EndHow::TurnedSlime if slime.is_some_and(|m| !self.is_genod(m)) => {
                GraveArise(M::GREEN_SLIME.0 as i16)
            }
            _ => return,
        };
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

    /// C `keepdogs(TRUE)` after an escape or an ascension, card E1.
    fn end_keepdogs(&mut self, _how: EndHow) {}

    /// C `finish_paybill` when bones are made and a shopkeeper took.
    // C: end.c really_done
    fn end_finish_paybill(&mut self, pending: PendingEnd, ev: &mut Vec<GameEvent>) {
        if pending.bones_ok && pending.taken {
            self.finish_paybill(ev);
        }
    }

    /// The hero's corpse and her grave, after the disclosure so that `#overview` has not
    /// told of it.
    // C: end.c really_done
    fn end_grave(&mut self, how: EndHow, pending: PendingEnd) -> Option<ItemId> {
        let form = self.hero.umonnum;
        let grave = pending.bones_ok && self.ending.ugrave_arise == GraveArise::NON_PM;
        if !grave || self.mv_no_corpse(form) {
            return None;
        }
        let upolyd = self.hero.upolyd();
        // base corpse on race when not poly'd: all role monsters are human
        let mnum = if upolyd {
            Some(form)
        } else {
            self.own_kinds()[1]
        };
        let (at, plname) = (self.hero_coord(), self.plname());
        let was_already_grave = matches!(self.level.get_tile(at), Tile::Grave { .. });
        let corpse = self.mk_named_object(K::CORPSE, mnum, Some(at), Some(&plname));
        let killer = self.ending.game.as_ref()?.killer.clone();
        let mut text = format!("{plname}, ");
        let left = BUFSZ - text.len();
        text += &self.formatkiller(&killer, how, left, Locale::En);
        self.make_grave(at, Some(&text));
        if let Tile::Grave { disturbed, .. } = *self.level.get_tile(at) {
            if !was_already_grave {
                let empty = true; // corpse isn't buried
                self.level.set_tile(at, Tile::Grave { disturbed, empty });
            }
        }
        Some(corpse)
    }

    /// Her gold with what her containers hold, and the points from `u.urexp` with it and
    /// the depth: C's score before the bones.
    // C: end.c really_done, "calculate score, before creating bones"
    fn end_score(&self, how: EndHow) -> (i64, i64) {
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

    /// The score and her gold become the game's.
    fn end_count_score(&mut self, how: EndHow) {
        let (score, umoney) = self.end_score(how);
        self.progress.urexp = score;
        if let Some(end) = self.ending.game.as_mut() {
            (end.score, end.done_money) = (score, umoney);
        }
    }

    /// "Your body rises from the dead as ..." (end.c:1351-1361), card E1.
    #[allow(clippy::ptr_arg)] // card E1 pushes its line
    fn end_rising(&mut self, _stopped: bool, _ev: &mut Vec<GameEvent>) {}

    /// C `savebones` when bones are made.
    // decided: bones in the debug mode: it makes none, so "Save bones?" is not asked
    // C: end.c really_done
    fn end_savebones(
        &mut self,
        how: EndHow,
        pending: PendingEnd,
        corpse: Option<ItemId>,
        ev: &mut Vec<GameEvent>,
    ) {
        if pending.bones_ok {
            let endtime = self.ending.game.as_ref().and_then(|end| end.endtime);
            self.savebones(how, endtime, corpse, ev);
        }
    }

    /// After an escape or an ascension: the valuables she carries count their cost and
    /// the artifacts their points.
    // not modelled: the pets' hit points and the cat's `d(adj_lev, 8)` (card E1)
    // C: end.c really_done
    fn end_valuables(&mut self) {
        let valuables = self.sorted_valuables();
        let add = |sum: i64, v: &EndValuable| sum.saturating_add(v.worth);
        let carried = valuables.iter().fold(self.progress.urexp, add);
        let score = carried.saturating_add(self.artifact_points(&self.invent()));
        self.progress.urexp = score;
        if let Some(end) = self.ending.game.as_mut() {
            (end.score, end.valuables) = (score, valuables);
        }
    }

    /// The event of the end, where C's `topten` writes its files.
    // C: end.c really_done, topten.c topten
    fn end_topten(&mut self, ev: &mut Vec<GameEvent>) {
        // card E2 makes the extended line (`writexlentry`); no event without it
        let xlog = String::new();
        if !xlog.is_empty() {
            ev.push(GameEvent::GameEnded { xlog });
        }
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
