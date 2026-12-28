//! The keys of the cursor that step to the things of the map, and the squares the map marks
//! while a question asks for one. A frontend holds one [`GetposCursor`] per cursor.
// C: getpos.c getpos

use nethacked_data::symbols::{cmap, MAP_SYMS};
use nethacked_sim::Coord;
use nethacked_sim::Gloc;

use crate::screen::{Cell, CellKind};
use crate::session::AgentSession;

/// The pairs of C's keys, the next one in the small letter (cmd.c `getpos.*`).
const KEYS: [(char, Gloc); 6] = [
    ('m', Gloc::Mons),
    ('o', Gloc::Objs),
    ('d', Gloc::Door),
    ('x', Gloc::Explore),
    ('a', Gloc::Interesting),
    ('z', Gloc::Valid),
];

/// How the squares a question takes are marked (C `getpos_hilite_state`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub enum MarkStyle {
    /// The background colour of the square (`bgcolors`, C's default).
    Background,
    /// C's `S_goodpos` symbol over the square, after `$`.
    Symbol,
    /// Not marked, after `$` again.
    Hidden,
}

impl MarkStyle {
    // C: getpos.c getpos_toggle_hilite_state
    fn next(self) -> Self {
        match self {
            Self::Background => Self::Hidden,
            Self::Hidden => Self::Symbol,
            Self::Symbol => Self::Background,
        }
    }
}

/// The squares of one kind and the one the cursor was on last.
#[derive(Debug, Clone)]
struct Found {
    squares: Vec<Coord>,
    at: usize,
}

#[derive(Debug, Clone)]
pub struct GetposCursor {
    lists: [Option<Found>; 6],
    marked: Vec<Coord>,
    style: MarkStyle,
}

impl Default for GetposCursor {
    fn default() -> Self {
        Self {
            lists: Default::default(),
            marked: Vec::new(),
            style: MarkStyle::Background,
        }
    }
}

/// C's mark of a square that the question takes (defsym.h `S_goodpos`, `HI_ZAP`).
pub fn goodpos_cell() -> Cell {
    let row = &MAP_SYMS[cmap::S_goodpos];
    Cell {
        ch: row.symbol,
        kind: CellKind::Zap,
        color: row.color,
        pet: false,
    }
}

impl GetposCursor {
    /// A cursor that opens for the pending question.
    pub fn open(session: &mut AgentSession) -> Self {
        let marked = session.world_mut().getpos_marked().unwrap_or_default();
        Self {
            marked,
            ..Self::default()
        }
    }

    /// The squares to mark and how; none when the question marks none or she hid them.
    pub fn marks(&self) -> (MarkStyle, &[Coord]) {
        match self.style {
            MarkStyle::Hidden => (MarkStyle::Hidden, &[]),
            style => (style, &self.marked),
        }
    }

    /// One key of the cursor at `at`: whether it is one of these keys, which move `at` or
    /// change the marks. `@` goes to the hero; `$` cycles the marks.
    // C: getpos.c getpos, NHKF_GETPOS_{MON,OBJ,DOOR,UNEX,INTERESTING,VALID}, SELF, SHOWVALID
    pub fn key(&mut self, session: &mut AgentSession, key: char, at: &mut Coord) -> bool {
        match key {
            '$' => {
                if !self.marked.is_empty() {
                    self.style = self.style.next();
                }
                true
            }
            '@' => {
                self.lists.iter_mut().flatten().for_each(|f| f.at = 0);
                *at = session.world().hero_coord();
                true
            }
            _ => self.step_to(session, key, at),
        }
    }

    fn step_to(&mut self, session: &mut AgentSession, key: char, at: &mut Coord) -> bool {
        let lower = key.to_ascii_lowercase();
        let Some(n) = KEYS.iter().position(|&(k, _)| k == lower) else {
            return false;
        };
        let found = self.lists[n].get_or_insert_with(|| Found {
            squares: session.world_mut().gather_locs(KEYS[n].1, false),
            at: 0,
        });
        // the hero's square is always the first, so there is one
        let count = found.squares.len().max(1);
        let back = key.is_ascii_uppercase();
        found.at = (found.at + if back { count - 1 } else { 1 }) % count;
        if let Some(&to) = found.squares.get(found.at) {
            *at = to;
        }
        true
    }
}
