//! Texts of the far look at an object (C `pager.c` `look_at_object`).

mod help;
mod in_sight;
mod look;

pub use in_sight::{InSight, RoomKnown};

use nethacked_types::Locale;

/// What an object on the map is stuck in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StuckIn {
    /// In no place, but under the floor.
    Buried,
    /// A fruit of a tree may still grow there.
    Tree {
        dangling: bool,
    },
    Stone,
    Wall,
    Door,
    Water,
    Lava,
}

impl StuckIn {
    /// What follows the name of the object.
    pub fn after_name(self, locale: Locale) -> &'static str {
        let (en, uk) = match self {
            Self::Buried => (" (buried)", " (закопано)"),
            Self::Tree { dangling: true } => (" dangling in a tree", " (на гілці дерева)"),
            Self::Tree { dangling: false } => (" stuck in a tree", " (у гілках дерева)"),
            Self::Stone => (" embedded in stone", " (у камені)"),
            Self::Wall => (" embedded in a wall", " (у стіні)"),
            Self::Door => (" embedded in a door", " (у дверях)"),
            Self::Water => (" in water", " (у воді)"),
            Self::Lava => (" in molten lava", " (у розплавленій лаві)"),
        };
        match locale {
            Locale::En => en,
            Locale::Uk => uk,
        }
    }
}
