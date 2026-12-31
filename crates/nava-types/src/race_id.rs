//! C's player races.

use serde::{Deserialize, Serialize};

/// Player Character Races.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub enum RaceId {
    #[default]
    Human,
    Elf,
    Dwarf,
    Gnome,
    Orc,
}
