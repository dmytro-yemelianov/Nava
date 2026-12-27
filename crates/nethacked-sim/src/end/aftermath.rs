//! The second half of C end.c `really_done`: what comes after the disclosure and the dump,
//! its steps as named functions in C's order.

use nethacked_arena::{ActorId, ItemId};
use nethacked_data::{ItemKindId as K, MonsterSpeciesId as M};
use nethacked_i18n::Messages;
use nethacked_types::{ItemClass, Locale, Tile, BUFSZ};

use super::arise::race_mnum;
use super::{EndHow, GraveArise, Killer, PendingEnd};
use crate::world::{say, SimulationWorld};
use crate::GameEvent;
use crate::{is_fake_amulet, is_real_amulet};

impl SimulationWorld {
    /// The second half, in C's order. `stopped` is C's `done_stopprint`.
    // C: end.c really_done
    pub(super) fn second_half(
        &mut self,
        pending: PendingEnd,
        stopped: bool,
        ev: &mut Vec<GameEvent>,
    ) {
        let Some((how, taken)) = self.ending.game.as_ref().map(|g| (g.how, g.taken)) else {
            return;
        };
        let got_out = matches!(how, EndHow::Escaped | EndHow::Ascended);
        let mydogs = match got_out {
            true => self.keepdogs(true, ev),
            false => Vec::new(),
        };
        // after the disclosure but before the bones
        if pending.bones_ok && taken {
            self.finish_paybill(ev);
        }
        let corpse = self.end_grave(how, pending);
        self.end_count_score(how);
        self.end_rising(stopped, ev);
        // decided: C asks "Save bones?" in the debug mode: bones in the debug mode, which
        // `can_make_bones` refuses
        if pending.bones_ok {
            let endtime = self.ending.game.as_ref().and_then(|g| g.endtime);
            self.savebones(how, endtime, corpse, ev);
        }
        let killer = self.noted_killer(how); // of what the bones left her
        if got_out {
            self.end_valuables(&mydogs, stopped);
        }
        self.topten((how, &killer), stopped, ev);
    }

    /// Her corpse and her grave, not in the levels' features of the overview; none of her
    /// when she rises, or leaves none.
    // C: end.c really_done
    fn end_grave(&mut self, how: EndHow, pending: PendingEnd) -> Option<ItemId> {
        let form = self.youmonst_data().and_then(|d| d.id);
        let form = form.and_then(|id| self.species_index(id));
        let leaves = form.is_some_and(|m| !self.mv_no_corpse(m));
        if !pending.bones_ok || self.ending.ugrave_arise != GraveArise::NON_PM || !leaves {
            return None;
        }
        // the race when she is not polymorphed: all role monsters are human
        let mnum = match self.hero.upolyd() {
            true => form,
            false => self.species_index(race_mnum(self.hero_race)),
        };
        let at = self.hero_coord();
        let was_already_grave = matches!(self.level.get_tile(at), Tile::Grave { .. });
        let plname = self.plname();
        let corpse = self.mk_named_object(K::CORPSE, mnum, Some(at), Some(&plname));
        let killer = self.ending.game.as_ref().map(|g| g.killer.clone());
        let start = format!("{plname}, ");
        // the stone goes with the bones to other games: it is C's English
        let death = killer.map(|k| {
            let siz = BUFSZ - start.chars().count();
            self.formatkiller(&k, how, siz, Locale::En)
        });
        let epitaph = start + &death.unwrap_or_default();
        self.make_grave(at, Some(&epitaph));
        if let Tile::Grave { disturbed, .. } = *self.level.get_tile(at) {
            if !was_already_grave {
                let empty = true; // corpse isn't buried
                self.level.set_tile(at, Tile::Grave { disturbed, empty });
            }
        }
        Some(corpse)
    }

    /// The score and her gold become the game's.
    // C: end.c really_done
    fn end_count_score(&mut self, how: EndHow) {
        let (score, umoney) = self.end_score(how);
        self.progress.urexp = score;
        if let Some(end) = self.ending.game.as_mut() {
            (end.score, end.done_money) = (score, umoney);
        }
    }

    /// "Your body rises from the dead as ...": told even when no bones are made, "so that its
    /// presence or absence doesn't tip off the player to new bones or their lack".
    // C: end.c really_done
    fn end_rising(&mut self, stopped: bool, ev: &mut Vec<GameEvent>) {
        let Some(species) = self.ending.ugrave_arise.species().filter(|_| !stopped) else {
            return;
        };
        let hero = &self.arena.actors[self.player_id];
        let name = nethacked_data::pmname(species, crate::monnam::mgender(hero));
        let slime = species == M::GREEN_SLIME;
        say(ev, &Messages::body_rises(name, slime, self.locale));
    }

    /// After an escape or an ascension: the valuables she carries count their cost, the
    /// artifacts their points, the pets that came along and the cat their hit points.
    // C: end.c really_done
    fn end_valuables(&mut self, mydogs: &[ActorId], stopped: bool) {
        let pack = self.invent();
        let mut valuables = self.sorted_valuables();
        let mut score = self.progress.urexp;
        for v in &valuables {
            score = score.saturating_add(v.worth);
        }
        score = score.saturating_add(self.artifact_points(&pack));
        let mut pets = Vec::new();
        for &mon in mydogs {
            let pet = &self.arena.actors[mon];
            pets.push(self.mon_nam(pet));
            if pet.tameness != 0 {
                score = score.saturating_add(i64::from(pet.hp));
            }
        }
        if self.ending.game.as_ref().is_some_and(|g| g.cat) {
            let housecat = self.ruleset.monster_by_id(M::HOUSECAT);
            let m_lev = housecat.map_or(0, |def| self.adj_lev(def));
            score = score.saturating_add(i64::from(self.d(m_lev, 8)));
        }
        let mut artifacts = Vec::new();
        if !stopped {
            self.artifact_score(&pack, &mut artifacts);
            for v in &mut valuables {
                let def = self.ruleset.item_by_id(v.typ);
                if def.is_some_and(|d| d.class != ItemClass::Gem) || v.typ <= K::JADE {
                    // C makes one of the kind to name it
                    let otmp = self.mksobj(v.typ, false, false);
                    self.disclose(otmp);
                    // C's is of 2, whatever the sum; a Ukrainian unit follows its number
                    let uk = self.locale == Locale::Uk;
                    v.unit = self.currency(if uk { v.worth } else { 2 });
                    self.obfree(otmp);
                }
            }
        }
        self.progress.urexp = score;
        if let Some(end) = self.ending.game.as_mut() {
            (end.score, end.valuables) = (score, valuables);
            (end.pets, end.artifacts) = (pets, artifacts);
        }
    }

    /// The killer with the Amulet she has, or after an escape: from the Astral Plane, where she
    /// offered it to the wrong god, or with a fake one.
    // C: part of end.c really_done
    fn noted_killer(&self, how: EndHow) -> Killer {
        let game = self.ending.game.as_ref();
        let mut killer = game.map(|g| g.killer.clone()).unwrap_or_default();
        let carried = self.invent();
        let mut carried = carried.iter().filter_map(|id| self.arena.items.get(*id));
        let escaped = how == EndHow::Escaped;
        let note = if carried.clone().any(is_real_amulet) {
            " (with the Amulet)"
        } else if escaped && self.u_uz() == self.dungeon.topology.astral_level {
            " (in celestial disgrace)"
        } else if escaped && carried.any(is_fake_amulet) {
            " (with a fake Amulet)"
        } else {
            ""
        };
        killer.name.push_str(note);
        killer
    }
}
