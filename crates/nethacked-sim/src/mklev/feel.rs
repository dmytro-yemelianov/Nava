//! What a hero who cannot see learns of a square by touch (C display.c).

#![allow(clippy::ptr_arg)] // C's `events` vector, for the engraving lines

use nethacked_data::symbols::cmap::{S_darkroom, S_room, S_stone};
use nethacked_data::{map_glyph, ItemKindId as K};
use nethacked_dungeon::{LastSeen, SeenGround};
use nethacked_types::{Coord, ItemDefinition, Tile};

use crate::engrave::place::engr_can_be_felt;
use crate::events::GameEvent;
use crate::world::SimulationWorld;

impl SimulationWorld {
    /// C `feel_location(x, y)`: the hero remembers what she feels at `at`: with
    /// her hands on the floor what lies there, from the air only the walls,
    /// doors and boulders.
    // C: display.c feel_location
    pub fn feel_location(&mut self, at: Coord, _events: &mut Vec<GameEvent>) {
        // she does not find the same unseen monster again each turn
        if self.level.remembered_unseen.contains(&at) && self.m_at(at).is_some() {
            return;
        }
        let tile = self.level.get_tile(at).clone();
        let deep = tile.is_pool() || tile.is_lava() || tile.is_ice();
        if self.plight.uinwater && !deep {
            return;
        }
        self.set_seenv(self.hero_coord(), at);
        if self.can_reach_floor(false) {
            if self.engr_at(at).is_some_and(engr_can_be_felt) {
                self.engraving_revealed(at);
            }
            self.map_location(at);
            self.feels_bc(at);
            self.feels_the_rogue_floor(at);
        } else if tile.is_obstructed() || tile.is_closed_door() {
            self.map_background(at);
        } else if let Some(boulder) = self.floor_boulder(at) {
            self.level.remembered_unseen.remove(&at);
            self.map_object(at, boulder);
        } else if matches!(tile, Tile::Door { .. }) || !(tile.is_room() || tile.is_pool()) {
            self.map_background(at);
        } else {
            self.feels_no_boulder(at, &tile);
        }
    }

    /// C `ep->erevealed = 1`.
    fn engraving_revealed(&mut self, at: Coord) {
        if let Some(ep) = self.level.engravings.get_mut(&at) {
            ep.erevealed = true;
        }
    }

    /// C `feel_newsym(x, y)`: a blind hero feels the square; for one who sees,
    /// the map is drawn after her move.
    // C: display.c feel_newsym
    pub(crate) fn feel_newsym(&mut self, at: Coord, events: &mut Vec<GameEvent>) {
        if self.blind() {
            self.feel_location(at, events);
        }
    }

    /// C's `if (Blind)` of `doclose`: she feels for the door at `at`. True when
    /// her map of the square changes, which takes her turn.
    // C: part of lock.c doclose
    pub(crate) fn blind_feels_for_door(&mut self, at: Coord, events: &mut Vec<GameEvent>) -> bool {
        if !self.blind() {
            return false;
        }
        let map = |w: &Self| {
            let level = &w.level;
            let unseen = level.remembered_unseen.contains(&at);
            (level.last_seen.get(&at).cloned(), unseen)
        };
        self.update_mapseen_for(at.x as i32, at.y as i32);
        let old = map(self);
        self.feel_location(at, events);
        map(self) != old
    }

    /// C `feeltrap(trap)`: like `seetrap`, but a hero who cannot see the trap at
    /// `at` knows of it too, and her map keeps it.
    // C: trap.c feeltrap; display.c map_trap
    pub(crate) fn feeltrap(&mut self, at: Coord) {
        self.seetrap(at);
        if let Some(glyph) = self.trap_glyph(at) {
            let trap = self.known_trap(at);
            self.level.remembered_unseen.remove(&at);
            self.level.remember(at, glyph, None);
            let saw = self.level.last_seen.entry(at).or_default();
            (saw.trap, saw.object) = (trap, None);
        }
        // newsym: in case it's beneath something; a square in sight is drawn
        // after her move
        let feels = !self.plight.uswallow && !self.plight.uinwater;
        if at == self.hero_coord() && !self.cansee(at) && feels {
            self.feel_location(at, &mut Vec::new());
        }
    }

    /// The Rogue level's floor that she felt stays on her map: `darkened` has every other
    /// level's.
    // C: display.c feel_location
    fn feels_the_rogue_floor(&mut self, at: Coord) {
        let saw = self.level.last_seen.get(&at);
        let bare = saw.is_some_and(|s| s.object.is_none() && s.trap.is_none());
        let ground = saw
            .and_then(|s| s.ground)
            .filter(|g| g.sym as usize == S_room);
        if let Some(ground) = ground.filter(|_| bare && self.is_rogue_level()) {
            let dark = SeenGround {
                sym: S_darkroom as u32,
                ..ground
            };
            self.remember_ground(at, self.cmap_glyph(S_darkroom), dark);
        }
    }

    /// `feel_location` over open floor or water, out of reach: only what she
    /// remembers there wrongly changes.
    // C: display.c feel_location
    fn feels_no_boulder(&mut self, at: Coord, tile: &Tile) {
        let saw = self.level.last_seen.get(&at);
        let object = saw.and_then(|s| s.object.as_ref());
        let kind = Some(ItemDefinition::Vanilla(K::BOULDER.c_name().to_owned()));
        let boulder = object.is_some_and(|o| o.definition == kind);
        let gone = boulder || self.level.remembered_unseen.contains(&at);
        if gone && *tile != Tile::Room {
            self.map_background(at);
            return;
        }
        let ground = saw.and_then(|s| s.ground.as_ref());
        let bare = saw.is_none_or(|s| s.object.is_none() && s.trap.is_none());
        // C's glyphs from S_stone up to S_darkroom
        if gone || (bare && ground.is_none_or(|g| (g.sym as usize) < S_darkroom)) {
            // with C's defaults of `dark_room` and `color` only the Rogue level
            // shows a felt floor as she remembers its light
            let sym = match self.is_rogue_level() && !self.level.waslit(at) {
                true => S_stone,
                false => S_room,
            };
            let floor = SeenGround {
                sym: sym as u32,
                moat: false,
                altar: None,
                lit: false,
                engraving: false,
            };
            self.remember_ground(at, map_glyph(sym), floor);
        }
    }

    /// C `_map_location(x, y, 1)`: the top object there, else a trap she knows
    /// of, else the terrain. The cloud that C draws over it for a hero who sees
    /// is no memory: the frontends draw it (`shown_region`).
    // C: display.c _map_location
    // C: region.c show_region
    pub(crate) fn map_location(&mut self, at: Coord) {
        let covered = self.covers_objects(at);
        let top = self.arena.items_at_floor(at).first().copied();
        if let Some(obj) = top.filter(|_| !covered) {
            self.level.remembered_unseen.remove(&at);
            self.map_object(at, obj);
            self.update_lastseentyp(at.x as i32, at.y as i32);
            return;
        }
        self.map_background(at);
        if let Some(glyph) = self.trap_glyph(at).filter(|_| !covered) {
            self.level.remember(at, glyph, None);
            let trap = self.known_trap(at);
            self.level.last_seen.entry(at).or_default().trap = trap;
        }
    }

    /// C `map_background(x, y, 1)`: the terrain takes the place of what she
    /// remembers.
    // C: display.c map_background
    pub(crate) fn map_background(&mut self, at: Coord) {
        let (glyph, ground) = (self.terrain_glyph(at), self.ground_at(at));
        self.remember_ground(at, glyph, ground);
    }

    /// The ground is all the hero remembers of the square.
    pub(crate) fn remember_ground(&mut self, at: Coord, glyph: (char, u8), ground: SeenGround) {
        self.level.remembered_unseen.remove(&at);
        self.level.remember(at, glyph, None);
        let saw = LastSeen {
            ground: Some(ground),
            trap: None,
            object: None,
        };
        self.level.last_seen.insert(at, saw);
    }

    fn floor_boulder(&self, at: Coord) -> Option<nethacked_arena::ItemId> {
        let here = self.arena.items_at_floor(at);
        here.into_iter()
            .find(|id| self.otyp(*id) == Some(K::BOULDER))
    }
}
