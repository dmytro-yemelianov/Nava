//! What the map shows a hallucinating hero in place of what is there: each
//! redraw imagines it anew, on the display's own stream.

use std::collections::HashSet;

use nethacked_arena::{ActorId, ActorSex, MApType};
use nethacked_data::{ItemKindId as K, MonsterSpeciesId, ObjIdx};
use nethacked_dungeon::Shown;
use nethacked_types::Coord;

use crate::world::SimulationWorld;

/// C `WARNCOUNT` (sym.h): the levels of a warning.
const WARNCOUNT: u32 = 6;

impl SimulationWorld {
    /// What a hallucinating hero imagines at `at`; `None` where the map shows
    /// the truth.
    // C: display.h glyph_at, while Hallucination
    pub fn imagined_at(&self, at: Coord) -> Option<Shown> {
        let shown = self.level.shown.get(&at).copied();
        shown.filter(|_| self.hallucination())
    }

    /// The map as a hallucinating hero sees it: every monster, warning and
    /// object in sight takes another look. Traps keep theirs. `seen` and
    /// `spotted` are of [`Self::compute_perception`].
    // not modelled: the imagined object that stays on a square she no longer
    // sees (M8c)
    // C: allmain.c moveloop_core; display.c see_monsters, see_objects,
    // see_traps, swallowed
    pub(super) fn imagine_the_map(&mut self, seen: &HashSet<Coord>, spotted: &HashSet<ActorId>) {
        self.level.shown.clear();
        if !self.hallucination() {
            return;
        }
        if self.plight.uswallow {
            return self.imagine_the_engulfer();
        }
        let mut piles: Vec<_> = self.floor_piles().into_keys().collect();
        piles.retain(|at| seen.contains(at));
        piles.sort_by_key(|c| (c.y, c.x));
        for at in piles {
            let looks = self.imagined_object(at);
            self.level.show(at, Some(looks));
        }
        for (at, _) in self.warnings() {
            let level = self.display.rn2(WARNCOUNT - 1) + 1;
            self.level.show(at, Some(Shown::Warning(level as u8)));
        }
        let mut monsters: Vec<_> = spotted.iter().copied().collect();
        monsters.retain(|&mon| mon != self.player_id);
        monsters.sort_unstable();
        for mon in monsters {
            let looks = self.imagined_monster(mon);
            self.level.show(self.arena.actors[mon].coord, looks);
            for at in self.tail_in_sight(mon, seen) {
                let looks = self.imagined_species_of(mon);
                self.level.show(at, Some(looks));
            }
        }
    }

    /// Each square round her takes the colour of another monster.
    // C: display.c swallowed, swallow_to_glyph
    fn imagine_the_engulfer(&mut self) {
        let here = self.hero_coord();
        for at in here.neighbors() {
            let species = self.random_species();
            self.level.show(at, Some(Shown::Swallowed(species)));
        }
    }

    /// The squares where she sees the tail of the long worm `mon`.
    // C: display.c newsym (worm_tail)
    fn tail_in_sight(&self, mon: ActorId, seen: &HashSet<Coord>) -> Vec<Coord> {
        let m = &self.arena.actors[mon];
        if m.mon.wormno == 0 || !self.canseemon(m) {
            return Vec::new();
        }
        let segments = self.worms.segments[usize::from(m.mon.wormno)].iter();
        let tail = segments.skip(1).filter(|c| c.x != 0 && seen.contains(c));
        tail.copied().collect()
    }

    /// The look of the top object at `at`: a statue is taken for a monster.
    // C: display.h obj_to_glyph
    fn imagined_object(&self, at: Coord) -> Shown {
        let top = self.arena.items_at_floor(at).first().copied();
        match top.is_some_and(|id| self.otyp(id) == Some(K::STATUE)) {
            true => self.imagined_statue(),
            false => self.any_object(),
        }
    }

    /// The look of `mon`, or of the object it plays; `None` for furniture,
    /// which looks the same to her.
    // C: display.c display_monster
    fn imagined_monster(&self, mon: ActorId) -> Option<Shown> {
        let statue = u32::from(K::STATUE.obj_index().c_otyp());
        Some(match self.disguise_shown(mon) {
            Some((MApType::Furniture, _)) => return None,
            Some((MApType::Object, otyp)) if otyp == statue => self.imagined_statue(),
            Some((MApType::Object, _)) => self.any_object(),
            _ => self.imagined_species_of(mon),
        })
    }

    /// Any species, of the gender of `mon`.
    // C: display.h random_monster, mon_to_glyph
    fn imagined_species_of(&self, mon: ActorId) -> Shown {
        Shown::Monster {
            species: self.random_species(),
            female: self.arena.actors[mon].sex == Some(ActorSex::Female),
        }
    }

    // C: display.h statue_to_glyph
    fn imagined_statue(&self) -> Shown {
        Shown::Monster {
            species: self.random_species(),
            female: self.display.rn2(2) != 0,
        }
    }

    // C: display.h random_obj_to_glyph
    fn any_object(&self) -> Shown {
        let otyp = ObjIdx(self.display.rn2(ObjIdx::COUNT as u32) as u16);
        let corpse = otyp == K::CORPSE.obj_index();
        Shown::Object {
            otyp: otyp.c_otyp().into(),
            corpsenm: corpse.then(|| self.random_species()),
        }
    }

    // C: display.h random_monster
    fn random_species(&self) -> i32 {
        self.display.rn2(MonsterSpeciesId::COUNT as u32) as i32
    }
}
