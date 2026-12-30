//! What the map shows a hallucinating hero in place of what is there: each
//! redraw imagines it anew, on the display's own stream.

use std::collections::HashSet;

use nethacked_arena::{ActorId, ActorSex, ItemId, MApType};
use nethacked_data::{ItemKindId as K, MonsterDef, MonsterSpeciesId, ObjIdx};
use nethacked_dungeon::Squares;
use nethacked_dungeon::{Posed, Shown};
use nethacked_types::Coord;

use crate::events::BriefGlyph;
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
    // C: allmain.c moveloop_core; display.c see_monsters, see_objects,
    // see_traps, swallowed
    pub(super) fn imagine_the_map(&mut self, seen: &Squares, spotted: &HashSet<ActorId>) {
        self.level.shown.clear();
        if !self.hallucination() {
            self.level.imagined_objects.clear();
            return;
        }
        self.level
            .imagined_objects
            .retain(|at, _| !seen.contains(at));
        if self.plight.uswallow {
            return self.imagine_the_engulfer();
        }
        let mut piles: Vec<_> = self.floor_piles().into_keys().collect();
        piles.retain(|at| seen.contains(*at));
        piles.sort_by_key(|c| (c.y, c.x));
        for at in piles {
            let looks = self.imagined_object(at);
            let remembered = match looks {
                Shown::Object { .. } => looks,
                _ => self.any_object(), // a statue is remembered as an object
            };
            self.remember_imagined(at, remembered);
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
            let at = self.arena.actors[mon].coord;
            let plays = self.arena.actors[mon].mon.m_ap_type == MApType::Object;
            let plays = plays && seen.contains(at) && self.disguise_in_sight(mon).is_some();
            let looks = match plays {
                true => Some(self.imagined_mimic(mon, at)),
                false => self.imagined_monster(mon),
            };
            self.level.show(at, looks);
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
    fn tail_in_sight(&self, mon: ActorId, seen: &Squares) -> Vec<Coord> {
        let m = &self.arena.actors[mon];
        if m.mon.wormno == 0 || !self.canseemon(m) {
            return Vec::new();
        }
        let segments = self.worms.segments[usize::from(m.mon.wormno)].iter();
        let tail = segments.skip(1).filter(|c| c.x != 0 && seen.contains(**c));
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

    /// The look of `mon` that plays no object in sight; `None` for furniture,
    /// which looks the same to her.
    // C: display.c display_monster
    fn imagined_monster(&self, mon: ActorId) -> Option<Shown> {
        match self.disguise_shown(mon) {
            Some((MApType::Furniture, _)) => None,
            _ => Some(self.imagined_species_of(mon)),
        }
    }

    /// The look of the mimic `mon` that plays an object in sight, at `at`: the
    /// object, which she remembers; of a statue a monster, and of a mimic
    /// that she senses any species, with an object to remember all the same.
    // C: display.c display_monster, map_object
    fn imagined_mimic(&mut self, mon: ActorId, at: Coord) -> Shown {
        let statue = u32::from(K::STATUE.obj_index().c_otyp());
        let mut looks = match self.arena.actors[mon].mon.mappearance == statue {
            true => self.imagined_statue(),
            false => self.any_object(),
        };
        let remembered = match looks {
            Shown::Object { .. } => looks,
            _ => self.any_object(),
        };
        self.level.imagined_objects.insert(at, remembered);
        self.remember_imagined(at, remembered);
        if self.disguise_shown(mon).is_none() {
            looks = self.imagined_species_of(mon); // sensed
        }
        looks
    }

    /// What she imagined stays on a square that she no longer sees.
    // C: display.c map_object
    fn remember_imagined(&mut self, at: Coord, looks: Shown) {
        let Shown::Object { otyp, corpsenm } = looks else {
            return;
        };
        if !self.level.flags.hero_memory {
            return;
        }
        let glyph = self.otyp_glyph(otyp);
        let posed = Posed::Object { otyp, corpsenm };
        self.level.remember(at, glyph, Some(posed));
        let mut saw = self.seen_pose(otyp, corpsenm);
        let seen = self.level.last_seen.entry(at).or_default();
        saw.pile = seen.object.as_ref().is_some_and(|o| o.pile);
        seen.object = Some(saw);
    }

    /// Any species, of the gender of `mon`.
    // C: display.h random_monster, mon_to_glyph
    fn imagined_species_of(&self, mon: ActorId) -> Shown {
        Shown::Monster {
            species: self.random_species(),
            female: self.arena.actors[mon].sex == Some(ActorSex::Female),
        }
    }

    /// The picture of a brief effect for a monster of `form`: any species while she
    /// hallucinates.
    // C: display.h mon_to_glyph
    pub(crate) fn brief_monster(&self, form: Option<&MonsterDef>) -> Option<BriefGlyph> {
        if self.hallucination() {
            return Some(BriefGlyph::Monster(self.random_species() as u16));
        }
        form?.id.map(|i| BriefGlyph::Monster(i.0))
    }

    /// The picture of a brief effect for `obj`: any object while she hallucinates, and any
    /// monster for a statue.
    // C: display.h obj_to_glyph
    pub(crate) fn brief_object(&self, obj: ItemId) -> Option<BriefGlyph> {
        let otyp = self.otyp(obj)?;
        if !self.hallucination() {
            return Some(BriefGlyph::Object(otyp.obj_index().c_otyp()));
        }
        let looks = match otyp == K::STATUE {
            true => self.imagined_statue(),
            false => self.any_object(),
        };
        match looks {
            Shown::Monster { species, .. } => Some(BriefGlyph::Monster(species as u16)),
            Shown::Object { otyp, .. } => Some(BriefGlyph::Object(otyp as u16)),
            _ => None,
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
