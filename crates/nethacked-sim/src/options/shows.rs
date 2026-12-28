//! The options that change what the map and the messages show.

use nethacked_data::option_defaults as d;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Shows {
    /// `iflags.wc_color`: the map in its colours.
    pub color: bool,
    /// `flags.dark_room`: the floor out of sight is shown apart.
    pub dark_room: bool,
    /// `iflags.hilite_pile`: a frontend marks a pile of objects.
    pub hilite_pile: bool,
    /// `flags.lit_corridor`: a dark corridor in sight is shown lit.
    pub lit_corridor: bool,
    /// `iflags.showdamage`: each damage to the hero is told.
    pub showdamage: bool,
}

impl Default for Shows {
    fn default() -> Self {
        Self {
            color: d::COLOR,
            dark_room: d::DARK_ROOM,
            hilite_pile: d::HILITE_PILE,
            lit_corridor: d::LIT_CORRIDOR,
            showdamage: d::SHOWDAMAGE,
        }
    }
}

impl Shows {
    /// The field of the option `name`.
    pub(super) fn flag(&mut self, name: &str) -> Option<&mut bool> {
        // typed: an option's name, options.c:489 parseoptions
        Some(match name {
            "color" => &mut self.color,
            "dark_room" => &mut self.dark_room,
            "hilite_pile" => &mut self.hilite_pile,
            "lit_corridor" => &mut self.lit_corridor,
            "showdamage" => &mut self.showdamage,
            _ => return None,
        })
    }
}
