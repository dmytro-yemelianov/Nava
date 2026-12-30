//! What stands on the map as the hero sees it, each named as `;` names it.

use nethacked_data::symbols::cmap::{
    S_corr, S_darkroom, S_litcorr, S_room, S_stone, S_trwall, S_vwall,
};
use nethacked_types::Coord;
use serde::Serialize;

use crate::screen::{on_rogue_level, Cell, CellKind};
use crate::session::AgentSession;

/// A monster, object, trap or feature that the map shows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Thing {
    pub x: usize,
    pub y: usize,
    /// The character the map shows there.
    pub ch: char,
    /// The words of `;`, without the character before them.
    pub what: String,
    /// The hero does not see it now: she remembers it.
    pub remembered: bool,
}

impl AgentSession {
    /// The things of the map, row by row. The hero is not one of them. The looks are made in
    /// one copy of the game: nothing is drawn and the hero learns nothing.
    pub fn things(&self) -> Vec<Thing> {
        let w = self.world();
        let background = [S_stone, S_room, S_darkroom, S_corr, S_litcorr];
        let background = background.into_iter().chain(S_vwall..=S_trwall);
        let plain: Vec<(char, u8)> = background.map(|sym| w.cmap_glyph(sym)).collect();
        // without colour a cell tells its character alone
        let colored = w.options.shows.color && !on_rogue_level(w);
        let is_thing = |cell: &Cell| match cell.kind {
            CellKind::Blank | CellKind::Hero => false,
            CellKind::Terrain | CellKind::Remembered => !plain
                .iter()
                .any(|&(ch, color)| ch == cell.ch && (!colored || color == cell.color)),
            _ => true,
        };
        let mut copy = w.clone();
        let mut things = Vec::new();
        for (y, row) in self.screen().rows.iter().enumerate() {
            for (x, cell) in row.iter().enumerate().filter(|(_, cell)| is_thing(cell)) {
                let Some(at) = Coord::new(x, y) else {
                    continue;
                };
                let line = copy.screen_description(at);
                let what = line.strip_prefix(cell.ch).unwrap_or(&line).trim_start();
                things.push(Thing {
                    x,
                    y,
                    ch: cell.ch,
                    what: what.to_string(),
                    remembered: cell.kind == CellKind::Remembered,
                });
            }
        }
        things
    }
}
