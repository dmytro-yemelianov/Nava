//! The commands at a square whose direction was `<` or `>`.

use serde::{Deserialize, Serialize};

/// A command that names a square when its direction lies on the map. With `<` or `>` it keeps
/// the direction, for C's `getdir` leaves such a one alone when the hero is confused.
// C: cmd.c getdir (`if (!u.dz) confdir(FALSE)`)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Vertical {
    Open,
    Close,
    Kick,
    Untrap,
}
