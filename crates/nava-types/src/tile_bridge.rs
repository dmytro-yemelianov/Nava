//! C's `drawbridgemask` (rm.h): which way a drawbridge's portcullis is, and
//! what its span covers.

use serde::{Deserialize, Serialize};

use crate::{Alignment, DoorState, Tile};

/// C `DB_NORTH` to `DB_WEST`: the way from the drawbridge to its portcullis.
// C: rm.h DB_DIR
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DbDir {
    North = 0,
    South = 1,
    East = 2,
    West = 3,
}

/// C `DB_MOAT`, `DB_LAVA`, `DB_ICE`, `DB_FLOOR`: what is under the span.
// C: rm.h DB_UNDER
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DbUnder {
    Moat = 0,
    Lava = 4,
    Ice = 8,
    Floor = 16,
}

impl Tile {
    /// The tile once C has set its `flags` to 0: an empty doorway, an altar of
    /// Moloch, a fountain nobody looted. What C keeps in `horizontal` stays.
    // C: rm.h struct rm, flags
    pub fn without_flags(&self) -> Tile {
        match *self {
            Tile::Door { .. } => Tile::Door {
                state: DoorState::NoDoor,
                trapped: false,
            },
            Tile::SecretDoor { .. } => Tile::SecretDoor {
                locked: false,
                trapped: false,
            },
            Tile::Altar { .. } => Tile::Altar {
                align: Alignment::Unaligned,
                shrine: false,
                sanctum: false,
            },
            Tile::Drawbridge { open, .. } => Tile::drawbridge_of(open, 0),
            Tile::Fountain { blessed, .. } => Tile::Fountain {
                looted: false,
                warned: false,
                blessed,
            },
            Tile::Throne { .. } => Tile::Throne { looted: false },
            Tile::Sink { .. } => Tile::Sink {
                pudding: false,
                dishwasher: false,
                ring: false,
            },
            Tile::Tree { .. } => Tile::Tree {
                looted: false,
                swarm: false,
            },
            Tile::Grave { disturbed, .. } => Tile::Grave {
                disturbed,
                empty: false,
            },
            Tile::Ice { .. } => Tile::Ice { was_moat: true },
            ref other => other.clone(),
        }
    }

    /// A drawbridge of C's `drawbridgemask`; `open` is `DRAWBRIDGE_DOWN`.
    pub fn drawbridge_of(open: bool, mask: u8) -> Tile {
        let dir = match mask & 3 {
            0 => DbDir::North,
            1 => DbDir::South,
            2 => DbDir::East,
            _ => DbDir::West,
        };
        let under = match mask & 28 {
            4 => DbUnder::Lava,
            8 => DbUnder::Ice,
            16 => DbUnder::Floor,
            _ => DbUnder::Moat,
        };
        Tile::Drawbridge { open, dir, under }
    }
}
