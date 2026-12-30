//! What the cursor looks at: the map as it is drawn now, a detection's or `#terrain`'s too, the
//! search for a symbol of it and the fast move that skips what looks alike.

// C's map symbol names (`cmap::S_ndoor`).
#![allow(non_upper_case_globals)]

use nethacked_core::Coord;
use nethacked_data::items::ItemKindId as K;
use nethacked_data::symbols::{cmap::*, MAP_SYMS};
use nethacked_data::MonsterSpeciesId;
use nethacked_dungeon::Posed;
use nethacked_types::{Tile, COLNO, ROWNO};

use super::is_door;
use crate::detect::{TER_OBJ, TER_TRP};
use crate::question::{BrowseView, MagicAsk, PendingQuestion};
use crate::screen::{screen_of, Screen};
use crate::throw::isok;
use crate::uhitm::Shown;
use crate::walls::SVALL;
use crate::world::SimulationWorld;

/// What tells two glyphs apart that are drawn alike: the kind of the monster, of the object and
/// whose corpse it is, a pile, the map symbol.
#[derive(Default, PartialEq)]
struct Look {
    drawn: Option<(char, u8, bool)>,
    species: Option<MonsterSpeciesId>,
    object: Option<(Option<K>, Option<usize>, bool)>,
    sym: Option<usize>,
}

impl SimulationWorld {
    /// What she looks about at after a detection or `#terrain` (C `iflags.terrainmode`).
    pub fn browsed(&self) -> Option<&BrowseView> {
        match self.pending.as_ref()? {
            PendingQuestion::Magic(q) => match &q.ask {
                MagicAsk::Browse { view } => Some(view),
                _ => None,
            },
            _ => None,
        }
    }

    /// [`Self::glyph_at`], or what the detection or `#terrain` she looks at draws there.
    /// Furniture that a mimic plays is a map symbol like any other.
    // C: display.h glyph_at
    pub(super) fn map_shows(&self, at: Coord) -> Shown {
        match self.drawn_at(at) {
            Shown::Posed(Posed::Furniture(sym)) => Shown::Cmap(sym as usize),
            shown => shown,
        }
    }

    fn drawn_at(&self, at: Coord) -> Shown {
        let Some(view) = self.browsed() else {
            return self.glyph_at(at);
        };
        if view.monsters.iter().any(|m| m.0 == at) {
            return Shown::Monster(None);
        }
        // the one drawn last lies on top
        if let Some(&(_, id)) = view.objects.iter().rfind(|o| o.0 == at) {
            return Shown::Object(id);
        }
        if !view.detects() {
            return self.terrain_shows(at, view.ter_typ);
        }
        if view.keeps_map() {
            return self.glyph_at(at);
        }
        let trap = self.shown_trap_sym(at).filter(|_| view.keeps_traps());
        match trap {
            None if at == self.hero_coord() => Shown::Monster(None),
            sym => Shown::Cmap(sym.unwrap_or(S_stone)),
        }
    }

    /// What `#terrain` draws at `at`.
    // C: detect.c reveal_terrain_getglyph
    fn terrain_shows(&self, at: Coord, which: u32) -> Shown {
        let drawn = self.reveal_terrain_getglyph(at, which);
        let is_drawn = |sym: &usize| self.ground_glyph(*sym, at) == drawn;
        if which & TER_OBJ != 0 {
            let floor = self.arena.items_at_floor(at);
            if let Some(id) = floor
                .into_iter()
                .find(|id| self.map_glyph_of(*id).0 == drawn)
            {
                return Shown::Object(id);
            }
            if let Some(posed @ Posed::Object { .. }) = self.remembered_pose(at) {
                return Shown::Posed(posed);
            }
        }
        if let Some(sym) = (self.shown_trap_sym(at)).filter(|_| which & TER_TRP != 0) {
            if self.cmap_glyph(sym) == drawn {
                return Shown::Cmap(sym);
            }
        }
        let ground = [
            Some(self.terrain_sym(at)),
            self.lastseen_sym(at),
            Some(self.terrain_sym_from(at, SVALL)),
            Some(S_room),
            Some(S_corr),
        ];
        let sym = ground.into_iter().flatten().find(is_drawn);
        Shown::Cmap(sym.unwrap_or(S_stone))
    }

    /// The symbol of the map drawn at `at`, an engraving's too; `None` for all that is no map
    /// symbol.
    // C: display.h glyph_is_cmap, glyph_to_cmap
    pub(crate) fn cmap_shown(&self, at: Coord) -> Option<usize> {
        let ground = self.browsed().is_none_or(BrowseView::keeps_map);
        match self.map_shows(at) {
            Shown::Cmap(sym) => Some(self.shows_engraving(at).filter(|_| ground).unwrap_or(sym)),
            _ => None,
        }
    }

    /// The symbol of what she remembers of `at` under a monster that stands there now.
    // C: `levl[x][y].glyph`, a cmap one
    pub(crate) fn cmap_remembered(&self, at: Coord) -> Option<usize> {
        let unseen = self.level.remembered_unseen.contains(&at);
        let saw = self.level.last_seen.get(&at)?;
        if unseen || saw.object.is_some() || self.level.posed.contains_key(&at) {
            return None;
        }
        match (saw.trap, saw.ground) {
            (Some(_), _) => self.seen_trap_sym(at),
            (None, Some(ground)) if ground.engraving => Some(self.engraving_sym(at)),
            (None, ground) => ground.map(|g| g.sym as usize),
        }
    }

    /// The map symbols that the key `key` looks for; none for a key that is no symbol.
    // C: getpos.c getpos, `matching`
    fn symbols_of(&self, key: char) -> Vec<usize> {
        let plain = |sym: &usize| {
            (S_stone..=S_trwall).contains(sym)
                || (S_room..=S_darkroom).contains(sym)
                || (S_corr..=S_litcorr).contains(sym)
                || (S_vodoor..=S_hcdoor).contains(sym)
                || *sym == S_ndoor
        };
        let trap = |sym: usize| (S_arrow_trap..=S_trapped_chest).contains(&sym);
        let engraving = |sym: usize| sym == S_engroom || sym == S_engrcorr;
        let matches = |sym: &usize| {
            key == MAP_SYMS[*sym].symbol
                || key == self.cmap_glyph(*sym).0
                || (key == '^' && trap(*sym))
                || (key == self.cmap_glyph(S_engroom).0 && engraving(*sym))
        };
        let syms = 0..MAP_SYMS.len();
        syms.filter(|sym| !plain(sym) && matches(sym)).collect()
    }

    /// The next square after `from`, row by row and round again, that shows the map symbol
    /// `key`. `None`: no symbol of the map has that key; `Some(None)`: she knows of no such.
    // C: getpos.c getpos, the loop over `matching`
    pub fn getpos_symbol(&self, key: char, from: Coord) -> Option<Option<Coord>> {
        let wanted = self.symbols_of(key);
        if wanted.is_empty() {
            return None;
        }
        let is = |sym: Option<usize>| sym.is_some_and(|sym| wanted.contains(&sym));
        let remembers = self.level.flags.hero_memory && self.browsed().is_none();
        let found = |at: &Coord| {
            is(self.cmap_shown(*at))
                || (remembers && is(self.cmap_remembered(*at)))
                || (key == '~' && self.known_vibrating_square_at(*at))
                || (self.level.seenv(*at) != 0 && is(Some(self.terrain_sym(*at))))
        };
        let row = |y| (1..COLNO).map(move |x| Coord::new_unchecked(x, y));
        let here = |at: &Coord| (at.y, at.x) <= (from.y, from.x);
        let after = (0..ROWNO).flat_map(row).filter(|at| !here(at));
        let before = (0..ROWNO).flat_map(row).filter(here);
        Some(after.chain(before).find(found))
    }

    /// Where the cursor at `from` comes to with a fast move by `(dx, dy)`: eight squares, or to
    /// the last one that looks as `from` does (`whatis_moveskip`).
    // C: getpos.c getpos, `gather_locs`' neighbour; the branch of the run keys
    pub fn getpos_fast(&self, from: Coord, (dx, dy): (i32, i32)) -> Coord {
        if !self.options.getpos.moveskip {
            return truncate_to_map(from, (8 * dx, 8 * dy));
        }
        let screen = screen_of(self);
        let look = self.look_there(from, &screen);
        let alike = |n: i32| {
            isok(
                from.x as isize + (n * dx) as isize,
                from.y as isize + (n * dy) as isize,
            )
            .is_some_and(|at| self.look_there(at, &screen) == look)
        };
        // at least one square, even on to another glyph
        let mut n = 1;
        while alike(n) && alike(n + 1) {
            n += 1;
        }
        truncate_to_map(from, (n * dx, n * dy))
    }

    fn look_there(&self, at: Coord, screen: &Screen) -> Look {
        let cell = screen.rows.get(at.y).and_then(|row| row.get(at.x));
        let mut look = Look {
            drawn: cell.map(|c| (c.ch, c.color, c.pet)),
            sym: self.cmap_shown(at),
            ..Look::default()
        };
        match self.map_shows(at) {
            Shown::Monster(None) => {
                look.species = self.m_at(at).and_then(|m| self.mdat(m)).and_then(|d| d.id);
            }
            Shown::Object(id) => {
                let pile = self.arena.items_at_floor(at).len() > 1;
                let corpsenm = self.seen_object(id, pile).corpsenm;
                look.object = Some((self.otyp(id), corpsenm, pile));
            }
            _ => {}
        }
        look
    }

    /// The squares of the room, the corridor or the water that she is in; in a doorway, of the
    /// side she turns to (`towards`).
    // C: getpos.c gloc_filter_init, gloc_filter_floodfill, gloc_filter_floodfill_matcharea
    pub(super) fn same_area(&self, (dx, dy): (i32, i32)) -> Vec<Coord> {
        let hero = self.hero_coord();
        let start = match matches!(self.level.get_tile(hero), Tile::Door { .. }) {
            true if (dx, dy) == (0, 0) => None,
            true => isok(hero.x as isize + dx as isize, hero.y as isize + dy as isize),
            false => Some(hero),
        };
        let Some(start) = start else {
            return Vec::new();
        };
        let class = area_class(self.terrain_sym(start));
        let mut area = vec![start];
        let mut next = 0;
        while let Some(&at) = area.get(next) {
            next += 1;
            for beside in beside(at) {
                let same =
                    self.level.seenv(beside) != 0 && area_class(self.terrain_sym(beside)) == class;
                if same && !area.contains(&beside) {
                    area.push(beside);
                }
            }
        }
        area
    }
}

/// The squares next to `at`, not across a corner.
pub(super) fn beside(at: Coord) -> impl Iterator<Item = Coord> {
    let (x, y) = (at.x as isize, at.y as isize);
    [(1, 0), (-1, 0), (0, 1), (0, -1)]
        .into_iter()
        .filter_map(move |(dx, dy)| isok(x + dx, y + dy))
}

/// The ground of one area: a room with its furniture, walls and trees, corridors, water, lava.
// C: getpos.c gloc_filter_classify_glyph
fn area_class(sym: usize) -> u8 {
    match sym {
        _ if is_door(sym) => 0,
        S_room..=S_darkroom | S_upstair..=S_fountain => 1,
        S_stone..=S_trwall | S_tree => 2,
        S_corr..=S_litcorr => 3,
        S_pool | S_water => 4,
        S_lava | S_lavawall => 5,
        _ => 0,
    }
}

/// `at` moved by `(dx, dy)`, cut at the edge of the map: a slanting move keeps its slant.
// C: getpos.c truncate_to_map
pub fn truncate_to_map(at: Coord, (mut dx, mut dy): (i32, i32)) -> Coord {
    let (x, y) = (at.x as i32, at.y as i32);
    let (right, bottom) = (COLNO as i32 - 1, ROWNO as i32 - 1);
    // the first column is not of the map
    if x + dx < 1 {
        dy -= dy.signum() * (1 - (x + dx));
        dx = 1 - x;
    } else if x + dx > right {
        dy += dy.signum() * (right - (x + dx));
        dx = right - x;
    }
    if y + dy < 0 {
        dx -= dx.signum() * -(y + dy);
        dy = -y;
    } else if y + dy > bottom {
        dx += dx.signum() * (bottom - (y + dy));
        dy = bottom - y;
    }
    Coord::new_unchecked((x + dx).max(1) as usize, (y + dy).max(0) as usize)
}
