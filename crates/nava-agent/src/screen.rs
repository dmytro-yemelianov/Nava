//! The engine's drawn screen, without its functions that take the world.

pub(crate) use nava_sim::screen::{
    detected_tails, hero_form, on_rogue_level, screen_of, screen_with, shown_under_water,
    species_glyph, worm_tails,
};
pub use nava_sim::screen::{Cell, CellKind, Screen};
