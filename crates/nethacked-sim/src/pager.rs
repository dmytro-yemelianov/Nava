//! The object that the map shows at a square (C `pager.c` `object_from_map`
//! and `look_at_object`).
//!
//! The map may show a type that no object there has: of a potion the hero has
//! not seen, only its class; to a hero who hallucinates, any type. C then
//! makes an object up for the look, with the draws of `mksobj`, and frees it.
//! `#name` and the far look of `;` and `/` (`look`) ask here.
//! What it says of a monster, the mark `I` and a warning is in `monster`.
// `that_is_a_mimic` names the object a mimic plays with `mimic_object`
// (makemon/appears.rs)

use nethacked_arena::{ActorId, ItemId, ItemLocation, MApType};
use nethacked_data::{ItemKindId as K, MonsterSpeciesId, ObjIdx};
use nethacked_dungeon::{Posed, Shown as Imagined};
use nethacked_i18n::objnam::{self, ObjKind, ObjView, TypeView};
use nethacked_i18n::StuckIn;
use nethacked_types::{Coord, ItemClass, ItemDefinition, Tile};

use crate::mkobj::species::Mndx;
use crate::throw::closed_door;
use crate::uhitm::Shown;
use crate::world::SimulationWorld;

pub(crate) mod checkfile;
pub use checkfile::InfoStep;
mod describe;
mod idtrap;
mod in_sight;
mod look;
mod lookat;
pub(crate) mod monster;
mod myself;
mod terrain;

/// What the map shows at a square that an object lies on.
#[derive(Debug, Clone, Copy)]
pub(crate) enum ObjGlyph {
    /// The look of this object.
    Of(ItemId),
    /// "Some potion" (C `glyph_is_generic_object`).
    Generic(ItemClass),
    /// A type that need not lie there, and the monster of a corpse or a statue: what a
    /// hallucinating hero sees, or what a mimic posed as.
    Type(ObjIdx, Option<Mndx>),
}

/// The object that a glyph stands for.
pub(crate) struct MapObject {
    /// The object that lies there; `None` for one made up for the look
    /// (C `fakeobj`).
    pub(crate) real: Option<ItemId>,
    /// What the hero knows of it.
    pub(crate) view: ObjView,
}

impl SimulationWorld {
    /// The object the map shows at `at`; on the hero's square only while she
    /// does not see herself.
    // C: glyph_at (display.h), where glyph_is_object
    pub(crate) fn object_glyph_at(&self, at: Coord) -> Option<ObjGlyph> {
        if self.cloud_glyph_at(at).is_some() {
            return None; // the map shows the cloud
        }
        let monster = self.actor_at(at);
        let (_, monsters) = self.compute_perception();
        let is_shown = |id: ActorId| match id == self.player_id {
            true => self.canspotself(),
            false => monsters.contains(&id),
        };
        if monster.is_some_and(is_shown) {
            return None; // the map shows the monster
        }
        self.remembered_object(at)
    }

    /// The object the hero remembers at `at`, also under a monster.
    // C: levl[x][y].glyph, where glyph_is_object
    pub(crate) fn remembered_object(&self, at: Coord) -> Option<ObjGlyph> {
        let shown = self.remembered_glyph(at)?;
        if let Some(posed) = self.remembered_pose(at) {
            return self.posed_object(posed); // out of sight: what she took it for
        }
        if self.statue_looks_alive(at) {
            return None;
        }
        if self.level.posed.contains_key(&at) {
            if let Some(imagined) = self.imagined_object_at(at) {
                return Some(imagined);
            }
        }
        let remembers_ground = self.remembered_sym(at, |drawn| drawn == shown).is_some();
        if remembers_ground && !self.cansee(at) {
            return None; // an object that came there since is not in her memory
        }
        let is_shown =
            |id: &ItemId| self.map_glyph_of(*id).0 == shown && self.is_as_remembered(*id, at);
        let Some(id) = self.arena.items_at_floor(at).into_iter().find(is_shown) else {
            return self.object_that_left(at);
        };
        if self.hallucination() {
            if let Some(imagined) = self.imagined_object_at(at) {
                return Some(imagined);
            }
        }
        Some(match self.map_glyph_of(id).1 {
            true => ObjGlyph::Generic(self.arena.items[id].class),
            false => ObjGlyph::Of(id),
        })
    }

    /// A hallucinating hero sees a monster in the statue on top of the pile at `at`, and
    /// remembers an object there.
    // C: display.c map_object, random_monster
    fn statue_looks_alive(&self, at: Coord) -> bool {
        let top = self.arena.items_at_floor(at).first().copied();
        self.hallucination()
            && top.is_some_and(|id| self.otyp(id) == Some(K::STATUE))
            && self.compute_perception().0.contains(at)
    }

    /// An object that the map still shows at `at` and that no longer lies there: one of its
    /// type under the floor, or its type alone.
    // C: part of `object_from_map` (pager.c)
    fn object_that_left(&self, at: Coord) -> Option<ObjGlyph> {
        if self.cansee(at) {
            return None; // in sight C shows what is there
        }
        let saw = self.level.last_seen.get(&at)?.object.as_ref()?;
        if saw.generic {
            return Some(ObjGlyph::Generic(saw.class));
        }
        let Some(ItemDefinition::Vanilla(name)) = &saw.definition else {
            return None;
        };
        let otyp = K::from_c_name(name)?.obj_index();
        let mut buried = self.buriedobjlist().into_iter();
        let under = buried.find(|&(id, c)| c == at && self.obj_idx(id) == Some(otyp));
        Some(match under {
            Some((id, _)) => ObjGlyph::Of(id),
            None => ObjGlyph::Type(otyp, saw.corpsenm),
        })
    }

    /// The type of the object a mimic posed as; `None` for furniture and the strange object.
    // C: display.h glyph_to_obj, glyph_to_body_corpsenm
    fn posed_object(&self, posed: Posed) -> Option<ObjGlyph> {
        let Posed::Object { otyp, corpsenm } = posed else {
            return None;
        };
        let otyp = ObjIdx::from_c_otyp(u16::try_from(otyp).ok()?)?;
        let body = corpsenm.and_then(|m| self.species_index(MonsterSpeciesId(m as u16)));
        Some(ObjGlyph::Type(otyp, body))
    }

    /// The type a hallucinating hero imagines at `at`; `None` where the map
    /// keeps the truth, as out of sight.
    // C: display.h random_obj_to_glyph, as glyph_at has it
    fn imagined_object_at(&self, at: Coord) -> Option<ObjGlyph> {
        self.glyph_object(self.imagined_at(at)?)
    }

    /// The object that the map shows as `shown`; `None` for a monster.
    // C: display.h glyph_to_obj, glyph_to_body_corpsenm
    fn glyph_object(&self, shown: Imagined) -> Option<ObjGlyph> {
        let Imagined::Object { otyp, corpsenm } = shown else {
            return None;
        };
        let otyp = ObjIdx::from_c_otyp(u16::try_from(otyp).ok()?)?;
        let body = corpsenm.and_then(|m| self.species_index(MonsterSpeciesId(m as u16)));
        Some(ObjGlyph::Type(otyp, body))
    }

    /// The object at `at` that the map shows as `glyph`, or one like it, which
    /// C makes: no object has a generic type, and one of a random type need
    /// not lie there. One next to the hero is seen up close.
    // C: part of `object_from_map` (pager.c)
    pub(crate) fn object_from_map(&mut self, glyph: ObjGlyph, at: Coord) -> MapObject {
        let (id, made_up) = match self.item_from_map(glyph, at) {
            Ok(found) => found,
            Err(view) => {
                return MapObject {
                    real: None,
                    view: *view,
                }
            }
        };
        let mut obj = self.real_object(id);
        if made_up {
            self.free_made_up(id);
            obj.real = None;
        }
        obj
    }

    /// The object that `glyph` stands for and whether it was made up, which
    /// [`Self::free_made_up`] then takes away; of a generic type only its look.
    // C: object_from_map (pager.c)
    fn item_from_map(
        &mut self,
        glyph: ObjGlyph,
        at: Coord,
    ) -> Result<(ItemId, bool), Box<ObjView>> {
        let (id, made_up) = match glyph {
            ObjGlyph::Of(id) => (id, false),
            ObjGlyph::Generic(class) => {
                self.next_ident(); // all that `mksobj` draws for it
                return Err(Box::new(generic_object(class)));
            }
            ObjGlyph::Type(otyp, body) => {
                let pile = self.arena.items_at_floor(at);
                match pile.into_iter().find(|id| self.obj_idx(*id) == Some(otyp)) {
                    Some(id) => (id, false),
                    None => (self.make_up(otyp, body, None, at), true),
                }
            }
        };
        self.observe_beside(id, at);
        Ok((id, made_up))
    }

    /// "if located at adjacent spot, mark it as having been seen up close"
    // C: part of `object_from_map` (pager.c)
    fn observe_beside(&mut self, id: ItemId, at: Coord) {
        if at.is_adjacent(self.hero_coord()) && self.observes() {
            self.observe_object(id);
        }
    }

    /// One object of the type, made for its name alone. It lies at `at` while
    /// it is named: its distance and the shop there count.
    // C: part of `object_from_map` (pager.c)
    fn make_up(
        &mut self,
        otyp: ObjIdx,
        body: Option<Mndx>,
        fruit: Option<i8>,
        at: Coord,
    ) -> ItemId {
        let id = match otyp.kind() {
            Some(kind) => self.mksobj(kind, false, false),
            // a look that the shuffle gave to no type: any object of its class
            None => self.mkobj(Some(self.objects.row(otyp).class), false),
        };
        if body.is_some() {
            self.put_corpsenm(id, body);
        }
        if otyp.kind() == Some(K::SLIME_MOLD) {
            let today = self.progress.history.fruits.current;
            self.arena.items[id].enchantment = fruit.unwrap_or(today);
        }
        if self.oclass(id) == Some(ItemClass::Coin) {
            self.arena.items[id].quantity = 2; // to force pluralization
        }
        self.arena.set_location(id, ItemLocation::Floor(at));
        id
    }

    /// Takes a made-up object away, with the timers that C stops.
    // C: part of `look_at_object` (pager.c)
    fn free_made_up(&mut self, id: ItemId) {
        self.arena.set_location(id, ItemLocation::Limbo);
        self.dealloc_obj(id);
    }

    /// `id` as the hero knows it now.
    pub(crate) fn real_object(&self, id: ItemId) -> MapObject {
        MapObject {
            real: Some(id),
            view: self.obj_view_unobserved(id),
        }
    }

    /// What getpos and farlook say of the object that the map shows at `at`:
    /// "a potion", "an ebony wand", "a dagger embedded in a wall". `None` if it
    /// shows none. A look at what is not itself on the map draws.
    pub fn look_at_object(&mut self, at: Coord) -> Option<String> {
        // a mimic there comes before an object of the type it plays
        if let Some(said) = self.look_at_mimic_object(at) {
            return Some(said);
        }
        if let Some(glyph) = self.object_glyph_at(at) {
            return Some(self.describe_object(glyph, at));
        }
        // a strange object that has left, no type an ObjGlyph can have
        match self.glyph_at(at) {
            Shown::Posed(Posed::Object { .. }) => Some(self.strange_object()),
            _ => None,
        }
    }

    /// `STRANGE_OBJECT`, which C makes for its name as any other type.
    // C: part of `look_at_object` (pager.c)
    pub(crate) fn strange_object(&mut self) -> String {
        self.next_ident(); // all that `mksobj` draws for it
        nethacked_i18n::t_explain("strange object", self.locale)
    }

    /// The object a mimic poses as at `at`: a made-up one of its type, seen
    /// up close next to a hero who sees, or "strange object" for
    /// `STRANGE_OBJECT`. To a hallucinating hero, the object she imagines.
    // C: pager.c look_at_object, object_from_map (`mimic_obj`); display.h
    // obj_to_glyph
    fn look_at_mimic_object(&mut self, at: Coord) -> Option<String> {
        let mon = self.m_at(at)?;
        let (MApType::Object, otyp) = self.disguise_shown(mon)? else {
            return None;
        };
        // a statue's glyph comes first (statue_to_glyph): the mimic's statue
        let statue = otyp == u32::from(K::STATUE.obj_index().c_otyp());
        if !statue {
            if let Some(imagined) = self.imagined_object_at(at) {
                return Some(self.describe_object(imagined, at));
            }
        }
        let Some(otyp) = u16::try_from(otyp).ok().and_then(ObjIdx::from_c_otyp) else {
            return Some(self.strange_object());
        };
        // a mimic as a corpse or a statue (has_mcorpsenm), or the fruit that was
        // the hero's when it took the shape
        let number = self.arena.actors[mon].mon.mcorpsenm;
        let is_fruit = otyp.kind() == Some(K::SLIME_MOLD);
        let fruit = number.filter(|_| is_fruit).map(|n| n as i8);
        let body = number.filter(|_| !is_fruit);
        let body = body.and_then(|m| self.species_index(MonsterSpeciesId(m as u16)));
        let id = self.make_up(otyp, body, fruit, at);
        self.observe_beside(id, at);
        let mimic = &mut self.arena.actors[mon].mon;
        if self.arena.items[id].obj.dknown || mimic.m_ap_dknown {
            mimic.m_ap_dknown = true; // M_AP_F_DKNOWN
            self.observe_object(id);
        }
        Some(self.name_on_map(id, true, at))
    }

    /// [`Self::look_at_object`] of a glyph already taken from the map.
    // C: part of `look_at_object` (pager.c)
    pub(crate) fn describe_object(&mut self, glyph: ObjGlyph, at: Coord) -> String {
        match self.item_from_map(glyph, at) {
            Ok((id, made_up)) => self.name_on_map(id, made_up, at),
            Err(generic) => {
                let name = objnam::doname_vague_quan(&generic, self.locale);
                name + self.stuck_words(at, None)
            }
        }
    }

    /// The name of `id`, which the map shows at `at`; a made-up one goes.
    // C: part of `look_at_object` (pager.c)
    fn name_on_map(&mut self, id: ItemId, made_up: bool, at: Coord) -> String {
        let name = match self.obj_view_unobserved(id).dknown {
            true => {
                // doname_with_price
                let name = self.distant_name(id, objnam::doname);
                let asked = self.asked_price(id);
                self.with_price(id, name, &asked)
            }
            false => self.distant_name(id, objnam::doname_vague_quan),
        };
        if made_up {
            self.free_made_up(id);
        }
        name + self.stuck_words(at, (!made_up).then_some(id))
    }

    fn stuck_words(&self, at: Coord, real: Option<ItemId>) -> &'static str {
        let stuck = self.stuck_in(at, real);
        stuck.map_or("", |what| what.after_name(self.locale))
    }

    /// What an object at `at` is stuck in; `real`, one that is not made up.
    // C: part of `look_at_object` (pager.c)
    fn stuck_in(&self, at: Coord, real: Option<ItemId>) -> Option<StuckIn> {
        let arboreal = self.level.flags.arboreal;
        if real.is_some_and(|id| self.arena.items[id].location == ItemLocation::Buried(at)) {
            return Some(StuckIn::Buried);
        }
        match self.level.get_tile(at) {
            tree if matches!(tree, Tile::Tree { .. }) || (arboreal && *tree == Tile::Stone) => {
                let dangling = real.is_some_and(|id| self.is_treefruit(id));
                Some(StuckIn::Tree { dangling })
            }
            Tile::Stone | Tile::SecretCorr => Some(StuckIn::Stone),
            Tile::Wall { .. } | Tile::DrawbridgeWall | Tile::SecretDoor { .. } => {
                Some(StuckIn::Wall)
            }
            door if closed_door(door) => Some(StuckIn::Door),
            pool if pool.is_pool() => Some(StuckIn::Water),
            lava if lava.is_lava() => Some(StuckIn::Lava),
            _ => None,
        }
    }
}

/// One object of the generic type of `class` (objects.h `GENERIC`), as
/// `mksobj` leaves it without `init`: nothing is known of it.
fn generic_object(class: ItemClass) -> ObjView {
    ObjView {
        typ: TypeView {
            class,
            kind: ObjKind::Plain,
            name_known: false,
            ..TypeView::default()
        },
        known: false,
        dknown: false,
        bknown: false,
        rknown: false,
        cknown: false,
        lknown: false,
        identified: false,
        ..ObjView::default()
    }
}
