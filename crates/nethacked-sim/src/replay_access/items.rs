//! The free functions, constants and types.

use crate::events::GameEvent;
use nethacked_core::nutrition::HungerState;
use nethacked_data::ItemDef;
use nethacked_dungeon::{Bubble, DungeonLevel};
use nethacked_types::Tile;

pub use crate::mtravel::Arrival;

pub const DBWALL: i8 = crate::vault::typ::DBWALL;
pub const TREE: i8 = crate::vault::typ::TREE;
pub const SDOOR: i8 = crate::walls::SDOOR;
pub const C_UHS: [HungerState; 7] = crate::hunger::C_UHS;
pub const POLY_CONTROLLED: i32 = crate::polyself::POLY_CONTROLLED;

pub fn say(events: &mut Vec<GameEvent>, text: &str) {
    crate::world::say(events, text);
}

pub fn shift_ways(level: &mut DungeonLevel, dnum: i16, by: i16) {
    crate::bones::shift_ways(level, dnum, by);
}

pub fn squares_of(b: &Bubble) -> Vec<(i32, i32)> {
    crate::mkmaze::bubbles::squares_of(b)
}

pub fn spell_level(def: &ItemDef) -> u32 {
    crate::u_init::spell_level(def)
}

pub fn level_features(level: &DungeonLevel) -> (u8, u8) {
    crate::terrain::level_features(level)
}

pub fn is_pudding(otyp: Option<nethacked_data::ItemKindId>) -> bool {
    crate::mkobj::kinds::is_pudding(otyp)
}

pub fn accessible_at(tile: &Tile) -> bool {
    crate::props::accessible_at(tile)
}

/// A stub with no world to report to.
pub fn entered_stub(name: &'static str) {
    crate::stubs::entered_stub(name);
}
