//! What the hero sees of a square now, in the form in which she remembers it
//! (`DungeonLevel::last_seen`). It draws nothing.

use std::collections::HashMap;

use nethacked_arena::{ActorId, ActorSex, ItemId, ItemLocation};
use nethacked_data::symbols::cmap::*;
use nethacked_data::{ItemKindId as K, ObjIdx};
use nethacked_dungeon::{LastSeen, Posed, SeenGround, SeenObject, SeenShape, SeenState};
use nethacked_types::{Coord, ItemClass, ItemDefinition, TrapType};

use super::symset::altar_color;
use super::{posed_as, trap_sym};
use crate::screen::CellKind;
use crate::SimulationWorld;

impl SimulationWorld {
    /// What the hero sees at `c`, a square in sight: `pile` is its top object and whether
    /// more lies under it, `pose` the mimic there that shows its disguise.
    // C: display.c _map_location, display_monster
    pub fn sight_of(
        &self,
        c: Coord,
        pile: Option<(ItemId, bool)>,
        pose: Option<ActorId>,
    ) -> LastSeen {
        let mut saw = LastSeen {
            ground: Some(self.ground_from(c, self.sides_with_view(c))),
            trap: self.known_trap(c),
            object: pile.map(|(id, more)| self.seen_object(id, more)),
        };
        let Some(mon) = pose else {
            return saw;
        };
        match posed_as(&self.arena.actors[mon].mon) {
            Some(Posed::Furniture(sym)) => {
                saw.object = None;
                saw.ground = Some(SeenGround {
                    sym,
                    moat: false,
                    altar: (sym as usize == S_altar).then(|| self.mimic_altar(mon)),
                    lit: self.level.lit_at(c),
                    engraving: false,
                });
            }
            Some(Posed::Object { otyp, corpsenm }) => {
                saw.object = Some(self.seen_pose(otyp, corpsenm));
            }
            None => {}
        }
        saw
    }

    /// The top object of every floor pile (C `vobj_at`), the highest chain number, the later
    /// slot among equals; and whether more lies under it.
    pub fn floor_piles(&self) -> HashMap<Coord, (ItemId, bool)> {
        let mut tops: HashMap<Coord, (u64, ItemId, bool)> = HashMap::new();
        for (id, item) in &self.arena.items {
            if let ItemLocation::Floor(c) = item.location {
                let top = tops.get(&c);
                let (link, first) = match top {
                    Some(&(link, first, _)) if link > item.link => (link, first),
                    _ => (item.link, id),
                };
                let more = top.is_some();
                tops.insert(c, (link, first, more));
            }
        }
        let tops = tops.into_iter();
        tops.map(|(c, (_, id, more))| (c, (id, more))).collect()
    }

    /// What is at `c` covers what lies there: water over a hero who is not in
    /// it, or lava.
    // C: display.h covers_objects
    pub fn covers_objects(&self, c: Coord) -> bool {
        let tile = self.level.get_tile(c);
        (tile.is_pool() && !self.plight.uinwater) || tile.is_lava()
    }

    /// The kind of a trap at `c` that the hero knows of (C `tseen`).
    pub fn known_trap(&self, c: Coord) -> Option<TrapType> {
        let trap = self.level.traps.get(&c)?;
        (trap.tseen).then_some(trap.trap_type)
    }

    /// The map shows the object `id` at `at`, and the hero remembers it.
    // C: display.c map_object
    pub(crate) fn map_object(&mut self, at: Coord, id: ItemId) {
        let glyph = self.map_glyph_of(id).0;
        let here = self.arena.items_at_floor(at);
        let pile = here.len() > 1 && here[0] == id; // display.h obj_is_piletop
        let object = self.seen_object(id, pile);
        self.level.remember(at, glyph, None);
        self.level.last_seen.entry(at).or_default().object = Some(object);
    }

    /// Whether the cell of `kind` drawn at `c` is the top of a pile: what is
    /// in sight now, else what she remembers.
    // C: display.h obj_is_piletop (`MG_OBJPILE`)
    pub fn shows_pile(&self, c: Coord, kind: CellKind) -> bool {
        match kind {
            CellKind::Object => self.arena.items_at_floor(c).len() > 1,
            CellKind::Remembered => {
                let saw = self.level.last_seen.get(&c);
                saw.is_some_and(|s| s.object.as_ref().is_some_and(|o| o.pile))
            }
            _ => false,
        }
    }

    /// What `unmap_object` leaves of the square: a trap the hero knows of, or the ground if
    /// she has seen the square. No object.
    // C: display.c unmap_object
    pub(crate) fn unmap_last_seen(&mut self, at: Coord) {
        let (trap, ground) = (self.known_trap(at), self.ground_at(at));
        let saw = self.level.last_seen.entry(at).or_default();
        saw.object = None;
        saw.trap = trap;
        if trap.is_none() {
            saw.ground = Some(ground);
        }
    }

    /// The ground at `c` as it is.
    // C: part of `back_to_glyph` (display.c)
    pub(crate) fn ground_at(&self, c: Coord) -> SeenGround {
        self.ground_from(c, self.level.seenv(c))
    }

    /// [`Self::ground_at`] of a square seen from the sides `seenv`.
    // C: part of `back_to_glyph` (display.c)
    fn ground_from(&self, c: Coord, seenv: u8) -> SeenGround {
        let altar = self.level.get_tile(c).altar_of();
        SeenGround {
            sym: self.terrain_sym_from(c, seenv) as u32,
            moat: self.level.get_tile(c).is_moat(),
            altar,
            lit: self.level.lit_at(c),
            engraving: self.engr_at(c).is_some_and(|ep| ep.erevealed),
        }
    }

    /// What the look of `id` tells; `pile`: more lies under it.
    // C: display.h obj_to_glyph
    pub fn seen_object(&self, id: ItemId, pile: bool) -> SeenObject {
        let item = &self.arena.items[id];
        let statue = K::STATUE.c_name();
        let shape = match &item.definition {
            _ if item.is_corpse() => SeenShape::Corpse,
            Some(ItemDefinition::Vanilla(sym)) if sym == statue => {
                let traits = item.saved_monster_traits.as_ref();
                SeenShape::Statue {
                    female: traits.is_some_and(|t| t.actor.sex == Some(ActorSex::Female)),
                }
            }
            _ => SeenShape::Object,
        };
        let body = shape != SeenShape::Object;
        SeenObject {
            definition: item.definition.clone(),
            name: item.name.clone(),
            class: item.class,
            shape,
            corpsenm: body.then(|| self.corpsenm_of(item)).flatten(),
            generic: !item.obj.dknown && self.obj_is_generic(item),
            state: self.seen_state(id),
            pile,
        }
    }

    /// The map symbol that she remembers at `at`, whatever has become of the square since: the
    /// trap or the ground of her memory, if `is_drawn` says that the map shows its glyph.
    /// `None` where she remembers an object.
    // C: `levl[x][y].glyph`; display.h glyph_is_cmap, glyph_to_cmap
    pub(crate) fn remembered_sym(
        &self,
        at: Coord,
        is_drawn: impl Fn((char, u8)) -> bool,
    ) -> Option<usize> {
        let saw = self.level.last_seen.get(&at);
        let saw = saw.filter(|saw| saw.object.is_none())?;
        let trap = saw.trap.map(trap_sym);
        if let Some(trap) = trap.filter(|&sym| is_drawn(self.cmap_glyph(sym))) {
            return Some(trap);
        }
        let ground = saw.ground?;
        let sym = ground.sym as usize;
        let (ch, color) = self.cmap_glyph(sym);
        let color = ground.altar.map_or(color, altar_color);
        is_drawn((ch, color)).then_some(sym)
    }

    /// Whether `id` can be the object that she remembers at `at`: another object may lie
    /// there now, which looks the same on the map. In sight the map shows what lies there.
    // C: part of `object_from_map` (pager.c), `otmp->otyp == glyphotyp`
    pub(crate) fn is_as_remembered(&self, id: ItemId, at: Coord) -> bool {
        let saw = self.level.last_seen.get(&at);
        let Some(saw) = saw.filter(|_| !self.cansee(at)) else {
            return true;
        };
        match &saw.object {
            Some(object) if object.generic => self.map_glyph_of(id).1,
            Some(object) => object.definition == self.arena.items[id].definition,
            None => true,
        }
    }

    /// The object a mimic poses as: the strange object for an `otyp` that is none.
    // C: display.c display_monster (M_AP_OBJECT)
    pub fn seen_pose(&self, otyp: u32, corpsenm: Option<i32>) -> SeenObject {
        let idx = u16::try_from(otyp).ok().and_then(ObjIdx::from_c_otyp);
        let kind = idx.and_then(ObjIdx::kind);
        let species = |n: i32| {
            let mut all = self.ruleset.monsters.iter();
            all.position(|d| d.id.is_some_and(|id| i32::from(id.0) == n))
        };
        SeenObject {
            definition: kind.map(|k| ItemDefinition::Vanilla(k.c_name().to_owned())),
            name: "strange object".to_owned(),
            class: kind.map_or(ItemClass::Illegal, |k| {
                self.objects.row(k.obj_index()).class
            }),
            shape: match kind {
                Some(K::CORPSE) => SeenShape::Corpse,
                Some(K::STATUE) => SeenShape::Statue { female: false },
                _ => SeenShape::Object,
            },
            corpsenm: corpsenm.and_then(species),
            generic: false,
            state: SeenState::default(),
            pile: false,
        }
    }
}
