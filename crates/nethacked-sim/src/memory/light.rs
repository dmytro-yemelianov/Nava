//! What the hero remembers of the light of a square (C `levl[x][y].waslit`), and how a dark
//! one looks from afar.

use nethacked_data::symbols::cmap::{S_corr, S_darkroom, S_litcorr, S_room, S_stone};
use nethacked_dungeon::SeenGround;
use nethacked_types::{Coord, Tile};

use crate::world::SimulationWorld;

impl SimulationWorld {
    /// The squares in sight are as lit as they are, and one that she would see if it were lit
    /// is dark.
    // C: part of vision.c vision_recalc and of display.c newsym
    pub(crate) fn remember_light(&mut self) {
        let (cansee, couldsee) = self.view_squares();
        for at in cansee.iter() {
            self.level.set_waslit(at, self.level.lit_at(at));
        }
        if self.blind() || self.plight.uswallow {
            return; // C goes past its loop
        }
        for at in couldsee.iter().filter(|at| !cansee.contains(*at)) {
            self.level.set_waslit(at, false);
        }
    }

    /// The symbol `sym` of the ground at `at` as the map has it: out of sight a corridor and a
    /// floor are dark, the Rogue level's floor only where she remembers it so (`DARKROOMSYM`).
    /// Without `dark_room` or `color` a lit square stays lit and an unlit floor is blank.
    // decided: C shows a corridor that was lit as lit, when she feels it, till its next newsym:
    // the frontends draw the screen from the world at each step
    // C: part of display.c newsym
    pub(crate) fn darkened(&self, at: Coord, sym: usize) -> usize {
        if self.cansee(at) {
            return sym;
        }
        let (rogue, waslit) = (self.is_rogue_level(), self.level.waslit(at));
        let shaded = self.options.shows.dark_room && self.options.shows.color;
        match self.level.get_tile(at) {
            Tile::Corr if sym == S_litcorr && (shaded || rogue || !waslit) => S_corr,
            Tile::Room if sym == S_room && shaded && !rogue => S_darkroom,
            Tile::Room if sym == S_room && !waslit => S_stone,
            _ => sym,
        }
    }

    /// What the map shows of `glyph`, remembered at `at`: a room's bare floor out of sight is
    /// the dark floor (on the Rogue level, nothing for a floor that was not lit).
    // C: display.c newsym (`S_room` to `DARKROOMSYM`)
    pub(crate) fn remembered_floor(&self, at: Coord, glyph: (char, u8)) -> (char, u8) {
        let saw = self.level.last_seen.get(&at);
        let bare = saw.is_some_and(|saw| {
            let floor = |g: &SeenGround| g.sym as usize == S_room && !g.engraving;
            saw.object.is_none() && saw.trap.is_none() && saw.ground.as_ref().is_some_and(floor)
        });
        match bare && glyph == self.cmap_glyph(S_room) {
            true => self.cmap_glyph(self.darkened(at, S_room)),
            false => glyph,
        }
    }

    /// The floor at `at`, all that she remembers there, is gone from her map if she remembers
    /// it dark.
    // C: part of display.c unmap_object
    pub(crate) fn forget_dark_floor(&mut self, at: Coord) {
        let saw = self.level.last_seen.get(&at);
        let floor = saw.is_some_and(|saw| {
            let bare = saw.object.is_none() && saw.trap.is_none();
            bare && saw
                .ground
                .is_some_and(|g| g.sym as usize == S_room && !g.engraving)
        });
        let marked = self.level.remembered_unseen.contains(&at);
        let dark = *self.level.get_tile(at) == Tile::Room && !self.level.waslit(at);
        if !floor || !dark || marked || self.level.posed.contains_key(&at) {
            return;
        }
        let glyph = self.cmap_glyph(S_stone);
        self.level.remember(at, glyph, None);
        if let Some(ground) = self
            .level
            .last_seen
            .get_mut(&at)
            .and_then(|s| s.ground.as_mut())
        {
            ground.sym = S_stone as u32;
        }
    }

    /// The dark floors of the Rogue level that she does not see are blank.
    // C: part of display.c newsym
    pub(super) fn rogue_floor_darkens(&mut self) {
        if !self.is_rogue_level() {
            return;
        }
        let mut known: Vec<Coord> = self.level.last_seen.keys().copied().collect();
        known.retain(|&at| !self.cansee(at));
        for at in known {
            self.forget_dark_floor(at);
        }
    }
}
