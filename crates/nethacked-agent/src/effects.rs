//! What a step drew for a moment and the map does not keep: the path of a
//! ray, the squares of a blast and a brief glyph (C `tmp_at(DISP_BEAM, ...)` to
//! `tmp_at(DISP_END, 0)`). A frontend draws each effect over the map, in
//! order, then lets it go.
//!
//! The engine gives the ray as [`GameEvent::RayDrawn`], the blast as
//! [`GameEvent::ExplosionDrawn`] and the rest as [`GameEvent::BriefDrawn`].

use nethacked_data::symbols::{cmap, MAP_SYMS};
use nethacked_sim::events::BriefGlyph;
use nethacked_sim::{Coord, GameEvent, SimulationWorld};
use serde::{Deserialize, Serialize};

use crate::screen::{Cell, CellKind};
use nethacked_data::NO_COLOR;

/// One thing drawn over the map.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScreenEffect {
    /// The squares of a ray in the order it flew, each with C's beam symbol
    /// (`|`, `-`, `\`, `/` by direction) and colour (by kind of ray).
    Ray { squares: Vec<(Coord, Cell)> },
    /// The squares of a blast, columns first, each with its part of C's
    /// explosion symbols (`S_expl_tl` to `S_expl_br`) and the colour of its
    /// kind (`explode_color`).
    Explosion { squares: Vec<(Coord, Cell)> },
    /// A glyph shown on some squares for a moment: a shield's sparkle, or a
    /// symbol, monster or object.
    Brief { squares: Vec<(Coord, Cell)> },
}

impl ScreenEffect {
    /// The squares of the effect in the order they are drawn, each with its
    /// cell: a frontend draws an effect by this, not by its variant.
    pub fn squares(&self) -> &[(Coord, Cell)] {
        match self {
            ScreenEffect::Ray { squares }
            | ScreenEffect::Explosion { squares }
            | ScreenEffect::Brief { squares } => squares,
        }
    }

    /// The same effect with no colour, as the Rogue level shows it.
    // C: display.c reset_glyphmap
    pub(crate) fn uncolour(&mut self) {
        let (Self::Ray { squares } | Self::Explosion { squares } | Self::Brief { squares }) = self;
        squares.iter_mut().for_each(|(_, c)| c.color = NO_COLOR);
    }
}

/// C `zapcolors[]` (display.c:2664), from `enum zap_colors` (display.h:280):
/// missile, fire, frost, sleep, death, lightning, poison gas, acid.
fn zap_color(beam: u8) -> u8 {
    // C display.h:280 `enum zap_colors`, from color.h (HI_ZAP is bright blue)
    const ZAP_COLOR_MISSILE: u8 = 12;
    const ZAP_COLOR_FIRE: u8 = 9;
    const ZAP_COLOR_FROST: u8 = 15;
    const ZAP_COLOR_DEATH: u8 = 0;
    const ZAP_COLOR_POISON_GAS: u8 = 2;
    const ZAP_COLOR_ACID: u8 = 11;
    match beam {
        0 | 3 => ZAP_COLOR_MISSILE, // missile, sleep
        1 => ZAP_COLOR_FIRE,
        2 | 5 => ZAP_COLOR_FROST, // frost, lightning
        4 => ZAP_COLOR_DEATH,
        6 => ZAP_COLOR_POISON_GAS,
        _ => ZAP_COLOR_ACID,
    }
}

/// One square of a ray from C's zap glyph `(beam << 2) | dir`
/// (`zapdir_to_glyph` less `GLYPH_ZAP_OFF`), as `mapglyph` shows it.
// C: mapglyph.c (GLYPH_ZAP_OFF)
fn zap_cell(glyph: u8) -> Cell {
    Cell {
        ch: MAP_SYMS[cmap::S_vbeam + usize::from(glyph & 3)].symbol,
        kind: CellKind::Zap,
        color: zap_color(glyph >> 2),
        pet: false,
    }
}

/// C `explodecolors[]` (display.c:2671), from `enum explode_colors`
/// (display.h:337): dark, noxious, muddy, wet, magical, fiery, frosty.
fn explode_color(expltype: u8) -> u8 {
    // C display.h:337 `enum explode_colors`, from color.h
    const EXPLODE_COLOR_DARK: u8 = 0; // CLR_BLACK
    const EXPLODE_COLOR_NOXIOUS: u8 = 2; // CLR_GREEN
    const EXPLODE_COLOR_MUDDY: u8 = 3; // CLR_BROWN
    const EXPLODE_COLOR_WET: u8 = 4; // CLR_BLUE
    const EXPLODE_COLOR_MAGICAL: u8 = 5; // CLR_MAGENTA
    const EXPLODE_COLOR_FIERY: u8 = 9; // CLR_ORANGE
    const EXPLODE_COLOR_FROSTY: u8 = 15; // CLR_WHITE
    match expltype {
        0 => EXPLODE_COLOR_DARK,
        1 => EXPLODE_COLOR_NOXIOUS,
        2 => EXPLODE_COLOR_MUDDY,
        3 => EXPLODE_COLOR_WET,
        4 => EXPLODE_COLOR_MAGICAL,
        5 => EXPLODE_COLOR_FIERY,
        _ => EXPLODE_COLOR_FROSTY,
    }
}

/// One square of a blast: `part` is its offset from `S_expl_tl`, as
/// `mapglyph` shows `explosion_to_glyph(expltype, idx)`.
// C: display.c (GLYPH_EXPLODE_*_OFF)
fn explosion_cell(expltype: u8, part: u8) -> Cell {
    Cell {
        ch: MAP_SYMS[cmap::S_expl_tl + usize::from(part)].symbol,
        kind: CellKind::Zap,
        color: explode_color(expltype),
        pet: false,
    }
}

/// The one cell of a brief effect. A shield's sparkle is the first of its four
/// symbols: the effect is not animated here.
// C: display.c shieldeff, tmp_at, flash_glyph_at
fn brief_cell(world: &SimulationWorld, glyph: BriefGlyph) -> Cell {
    let (ch, color, kind) = match glyph {
        BriefGlyph::Shield => map_glyph(cmap::S_ss1),
        BriefGlyph::Cmap(n) => map_glyph(usize::from(n)),
        BriefGlyph::Monster(n) => {
            let (ch, color) = crate::screen::species_glyph(world, i32::from(n));
            (ch, color, CellKind::Monster)
        }
        BriefGlyph::Object(n) => {
            let (ch, color) = world.otyp_glyph(u32::from(n));
            (ch, color, CellKind::Object)
        }
        BriefGlyph::Invisible => ('I', NO_COLOR, CellKind::Monster),
    };
    Cell {
        ch,
        kind,
        color,
        pet: false,
    }
}

/// A map symbol by its C `enum screen_symbols` number; a blank past the table.
fn map_glyph(n: usize) -> (char, u8, CellKind) {
    let (ch, color) = MAP_SYMS
        .get(n)
        .map_or((' ', NO_COLOR), |s| (s.symbol, s.color));
    (ch, color, CellKind::Zap)
}

/// The effects of the events of a step, in order.
pub(crate) fn effects_of(events: &[GameEvent], world: &SimulationWorld) -> Vec<ScreenEffect> {
    events
        .iter()
        .filter_map(|e| match e {
            GameEvent::RayDrawn { squares } => Some(ScreenEffect::Ray {
                squares: squares.iter().map(|&(c, g)| (c, zap_cell(g))).collect(),
            }),
            GameEvent::ExplosionDrawn { expltype, squares } => Some(ScreenEffect::Explosion {
                squares: squares
                    .iter()
                    .map(|&(c, part)| (c, explosion_cell(*expltype, part)))
                    .collect(),
            }),
            GameEvent::BriefDrawn { glyph, squares } => {
                let cell = brief_cell(world, *glyph);
                Some(ScreenEffect::Brief {
                    squares: squares.iter().map(|&c| (c, cell)).collect(),
                })
            }
            _ => None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_brief_effect_shows_its_glyph_on_every_square() {
        let session = crate::AgentSession::new(1).unwrap();
        let squares = vec![Coord::new_unchecked(3, 4), Coord::new_unchecked(5, 4)];
        let of = |glyph| {
            let squares = squares.clone();
            let event = GameEvent::BriefDrawn { glyph, squares };
            effects_of(&[event], session.world()).remove(0)
        };
        let shield = of(BriefGlyph::Shield);
        assert_eq!(shield.squares().len(), 2);
        assert_eq!(
            (shield.squares()[0].1.ch, shield.squares()[1].1.color),
            ('0', 12)
        );
        let newt = of(BriefGlyph::Monster(
            nethacked_data::MonsterSpeciesId::NEWT.0,
        ));
        assert_eq!(newt.squares()[0].1.ch, ':');
    }
}
