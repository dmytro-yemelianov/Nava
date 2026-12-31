//! The answer to a question of the engine.

use super::PickKey;
use crate::grid::Coord;
use serde::{Deserialize, Serialize};

/// The hero's answer to the question the engine is waiting on (see
/// `super::ActionAst::Answer`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Reply {
    /// `y` of a yes/no question.
    Yes,
    /// `n` of a yes/no question.
    No,
    /// `q`, or Escape: leave the question.
    Quit,
    /// The line typed at a `getlin` prompt.
    Text(String),
    /// The rows picked from a menu: each is a row's index and a count (0: all
    /// of it).
    Picks(Vec<(usize, u32)>),
    /// The rows that `A` of a menu of kinds takes by itself; none: she chose `A` alone, which
    /// picks nothing.
    Auto(Vec<usize>),
    /// The square chosen with the cursor (`getpos`), picked with `.`.
    Position(Coord),
    /// The same, picked with the named one of C's four keys.
    Pick(Coord, PickKey),
    /// `a` of a yes/no/all/quit question.
    All,
}
