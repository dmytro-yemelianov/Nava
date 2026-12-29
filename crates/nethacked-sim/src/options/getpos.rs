//! The options that the cursor's own keys change too (C getpos.c getpos).

use nethacked_data::option_defaults as d;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GetposOptions {
    /// `iflags.autodescribe`, `#`: the cursor tells what is under it.
    pub autodescribe: bool,
    /// `iflags.getpos_coords`: `n` none, `c` compass, `f` full compass, `m` map, `s` screen.
    pub coord: char,
    /// `iflags.getloc_filter` (`whatis_filter`), `"`: `n`one, in `v`iew, in the same `a`rea.
    pub filter: char,
    /// `iflags.getloc_usemenu` (`whatis_menu`), `!`: a menu of the possible targets.
    pub menu: bool,
    /// `iflags.getloc_moveskip` (`whatis_moveskip`), `*`: a fast move skips what looks alike.
    pub moveskip: bool,
}

impl Default for GetposOptions {
    fn default() -> Self {
        Self {
            autodescribe: d::AUTODESCRIBE,
            coord: d::WHATIS_COORD,
            filter: d::WHATIS_FILTER,
            menu: d::WHATIS_MENU,
            moveskip: d::WHATIS_MOVESKIP,
        }
    }
}
