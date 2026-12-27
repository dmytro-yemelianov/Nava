//! The brief effects C draws over the map (display.c): they are events for the frontends,
//! draw at most from the display's own stream and leave the world as it is.

use crate::events::{BriefGlyph, GameEvent};
use crate::world::SimulationWorld;
use nethacked_arena::ItemId;
use nethacked_types::{ActorId, Coord};

impl SimulationWorld {
    /// One brief effect on `at`, which is left out when she does not see the square.
    pub(crate) fn brief(&self, at: Coord, glyph: BriefGlyph, events: &mut Vec<GameEvent>) {
        if self.cansee(at) {
            let squares = vec![at];
            events.push(GameEvent::BriefDrawn { glyph, squares });
        }
    }

    /// `explode`'s shields on the squares of the blast with someone who resists it.
    // C: part of explode.c explode
    pub(crate) fn blast_shields(&self, squares: Vec<Coord>, events: &mut Vec<GameEvent>) {
        if !squares.is_empty() {
            let glyph = BriefGlyph::Shield;
            events.push(GameEvent::BriefDrawn { glyph, squares });
        }
    }

    /// C `shieldeff(x, y)`: the sparkle of magic that does nothing. The option `sparkle` is
    /// the frontends', which leave the event out.
    // C: display.c shieldeff
    pub(crate) fn shieldeff(&self, at: Coord, events: &mut Vec<GameEvent>) {
        self.brief(at, BriefGlyph::Shield, events);
    }

    /// [`SimulationWorld::shieldeff`] on the hero.
    pub(crate) fn shieldeff_hero(&self, events: &mut Vec<GameEvent>) {
        self.shieldeff(self.hero_coord(), events);
    }

    /// [`SimulationWorld::shieldeff`] on the monster `mon`.
    pub(crate) fn shieldeff_on(&self, mon: ActorId, events: &mut Vec<GameEvent>) {
        self.shieldeff(self.arena.actors[mon].coord, events);
    }

    /// C `flash_glyph_at(x, y, glyph, repeatcount)`: what was found blinks, seen or not.
    // C: display.c flash_glyph_at
    pub(crate) fn flash_glyph_at(&self, at: Coord, glyph: BriefGlyph, events: &mut Vec<GameEvent>) {
        let squares = vec![at];
        events.push(GameEvent::BriefDrawn { glyph, squares });
    }

    /// C `flash_mon(mtmp)`: `mon` blinks into sight, seen or not.
    // C: mon.c flash_mon
    pub(crate) fn flash_mon(&self, mon: ActorId, events: &mut Vec<GameEvent>) {
        if let Some(glyph) = self.brief_monster(self.mdat(mon)) {
            self.flash_glyph_at(self.arena.actors[mon].coord, glyph, events);
        }
    }

    /// `throwit`'s picture of the thing where it breaks.
    // C: part of dothrow.c throwit
    pub(crate) fn flash_breaking(&self, obj: ItemId, at: Coord, events: &mut Vec<GameEvent>) {
        // C draws the glyph whether or not she sees the square
        if let Some(glyph) = self.brief_object(obj) {
            self.brief(at, glyph, events);
        }
    }
}
