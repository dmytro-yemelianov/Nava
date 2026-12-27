//! `#lookaround` (C cmd.c `dolookaround`): the room the hero is in and what she sees, in lines
//! that each say where.

// C's map symbol names (`cmap::S_corr`).
#![allow(non_upper_case_globals)]

use nethacked_core::Coord;
use nethacked_data::symbols::cmap::{S_corr, S_litcorr};
use nethacked_dungeon::room::ROOMOFFSET;
use nethacked_i18n::{Messages, RoomKnown};
use nethacked_types::{Tile, COLNO, ROWNO};

use crate::events::GameEvent;
use crate::splev::selection::Selection;
use crate::uhitm::Shown;
use crate::vault::typ::is_room;
use crate::world::{say, NhRect, SimulationWorld};

/// Whether the flood that finds a room goes on over the square.
// C: cmd.c dolookaround_floodfill_findroom
fn dolookaround_floodfill_findroom(w: &SimulationWorld, x: i32, y: i32) -> bool {
    let Some(at) = square(x, y) else {
        return false;
    };
    !w.level.get_tile(at).is_stwall()
        && !matches!(
            w.level.get_tile(at),
            Tile::Door { .. }
                | Tile::Tree { .. }
                | Tile::Water
                | Tile::LavaWall
                | Tile::IronBars
                | Tile::SecretCorr
                | Tile::SecretDoor { .. }
                | Tile::Drawbridge { open: false, .. }
        )
}

fn square(x: i32, y: i32) -> Option<Coord> {
    Coord::new(usize::try_from(x).ok()?, usize::try_from(y).ok()?).filter(|c| c.x > 0)
}

/// The squares of a selection.
fn squares(sel: &mut Selection) -> (NhRect, Vec<Coord>) {
    let mut rect = NhRect::default();
    sel.selection_getbounds(&mut rect);
    let columns = i32::from(rect.lx)..=i32::from(rect.hx);
    let all = columns.flat_map(|x| (rect.ly..=rect.hy).map(move |y| (x, i32::from(y))));
    let inside = all.filter(|&(x, y)| sel.selection_getpoint(x, y) != 0);
    (rect, inside.filter_map(|(x, y)| square(x, y)).collect())
}

impl SimulationWorld {
    // C: cmd.c dolookaround
    pub(crate) fn dolookaround(&mut self, events: &mut Vec<GameEvent>) {
        let hero = self.hero_coord();
        let mut corr_next2u = true;
        match *self.level.get_tile(hero) {
            Tile::Corr => {} // mention corridors next to you
            Tile::Door { .. } => {
                // describe the rooms next to you
                for (dx, dy) in [(-1, 0), (0, -1), (1, 0), (0, 1)] {
                    let beside = square(hero.x as i32 + dx, hero.y as i32 + dy);
                    if let Some(at) =
                        beside.filter(|&at| is_room(self.level.get_tile(at).typ() as i8))
                    {
                        self.lookaround_known_room(at, events);
                    }
                }
            }
            _ => {
                self.lookaround_known_room(hero, events);
                corr_next2u = false;
            }
        }
        for y in 0..ROWNO {
            for x in 1..COLNO {
                let at = Coord::new_unchecked(x, y);
                if at == hero || !self.cansee(at) && !corr_next2u {
                    continue;
                }
                // GFILTER_VIEW: only what she sees
                let told = self.cansee(at) && self.gather_locs_interesting(at)
                    || corr_next2u && self.shows_corridor(at);
                if told {
                    let what = self.first_match(at);
                    say(events, &self.with_place(at, &format!("{what}.")));
                }
            }
        }
    }

    // C: part of dolookaround (cmd.c), `iscorr`
    fn shows_corridor(&self, at: Coord) -> bool {
        matches!(self.glyph_at(at), Shown::Cmap(S_corr | S_litcorr))
    }

    /// The size of the room or the cave at `at`, as well as she knows it.
    // C: cmd.c lookaround_known_room
    fn lookaround_known_room(&mut self, at: Coord, events: &mut Vec<GameEvent>) {
        let mut sel = Selection::selection_new();
        let making = self.making.is_some();
        self.set_selection_floodfillchk(dolookaround_floodfill_findroom);
        sel.selection_floodfill(self, at.x as i32, at.y as i32, true);
        if !making {
            self.making = None; // no level is being made
        }
        let here = at == self.hero_coord();
        let room = self.hero_rooms.urooms[0] >= ROOMOFFSET;
        let known = if self.u_have_seen_whole_selection(&mut sel) {
            Some(match here && self.u_can_see_whole_selection(&mut sel) {
                true => RoomKnown::IsIn,
                false => RoomKnown::Remembers,
            })
        } else {
            (self.u_have_seen_bounds_selection(&mut sel)).then_some(RoomKnown::Guesses)
        };
        let line = match known {
            Some(known) => {
                let size = sel.selection_size_description();
                Messages::known_room(known, here, &size, room, self.locale)
            }
            None => Messages::unknown_room(here, self.locale).to_string(),
        };
        match here {
            true => say(events, &line),
            false => say(events, &self.with_place(at, &line)),
        }
    }

    fn unexplored(&self, at: Coord) -> bool {
        self.glyph_at(at) == Shown::Unexplored
    }

    // C: cmd.c u_have_seen_whole_selection
    fn u_have_seen_whole_selection(&self, sel: &mut Selection) -> bool {
        !squares(sel).1.into_iter().any(|at| self.unexplored(at))
    }

    // C: cmd.c u_have_seen_bounds_selection
    fn u_have_seen_bounds_selection(&self, sel: &mut Selection) -> bool {
        let (rect, inside) = squares(sel);
        let at_edge = |at: &Coord| {
            let (x, y) = (at.x as i16, at.y as i16);
            x == rect.lx || x == rect.hx || y == rect.ly || y == rect.hy
        };
        let mut edges = inside.into_iter().filter(at_edge);
        !edges.any(|at| self.unexplored(at))
    }

    // C: cmd.c u_can_see_whole_selection
    fn u_can_see_whole_selection(&self, sel: &mut Selection) -> bool {
        squares(sel).1.into_iter().all(|at| self.cansee(at))
    }
}
