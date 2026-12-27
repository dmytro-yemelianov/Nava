//! The squares a cursor steps to and the ones the map marks (C getpos.c `gather_locs`,
//! `getpos_sethilite`).

// C's map symbol names (`cmap::S_ndoor`).
#![allow(non_upper_case_globals)]

use nethacked_core::Coord;
use nethacked_data::items::ItemKindId as K;
use nethacked_data::symbols::cmap::*;
use nethacked_dungeon::Posed;
use nethacked_types::{COLNO, ROWNO};

use super::is_door;
use crate::question::{ItemsAsk, MagicAsk, PendingQuestion};
use crate::uhitm::Shown;
use crate::world::SimulationWorld;

/// C `enum gloctypes`: what a pair of keys of the cursor steps to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gloc {
    /// `m`, `M`
    Mons,
    /// `o`, `O`
    Objs,
    /// `d`, `D`
    Door,
    /// `x`, `X`: a square next to an unexplored one.
    Explore,
    /// `a`, `A`
    Interesting,
    /// `z`, `Z`: a square the question takes.
    Valid,
}

/// The map squares, column by column as C's loops go.
fn squares() -> impl Iterator<Item = Coord> {
    (1..COLNO).flat_map(|x| (0..ROWNO).map(move |y| Coord::new_unchecked(x, y)))
}

impl SimulationWorld {
    /// The squares of the kind `gloc`, the nearest first; hers is always the first. With
    /// `in_view` only those she sees (C `getloc_filter`).
    // C: getpos.c gather_locs, cmp_coord_distu
    pub fn gather_locs(&mut self, gloc: Gloc, in_view: bool) -> Vec<Coord> {
        let hero = self.hero_coord();
        let worth =
            |at: &Coord| *at == hero || ((!in_view || self.cansee(*at)) && self.is_gloc(*at, gloc));
        let mut found: Vec<Coord> = squares().filter(worth).collect();
        let far = |at: &Coord| at.x.abs_diff(hero.x).max(at.y.abs_diff(hero.y));
        found.sort_by_key(|at| (far(at), at.y, at.x));
        found
    }

    /// The squares the map marks while the pending question asks for one; `None` when it marks
    /// none. Her own square is never marked.
    // C: getpos.c getpos_sethilite; apply.c display_jump_positions, display_polearm_positions,
    // display_grapple_positions; read.c display_stinking_cloud_positions; spell.c
    // display_spell_target_positions
    pub fn getpos_marked(&mut self) -> Option<Vec<Coord>> {
        let hero = self.hero_coord();
        self.getpos_getvalid(hero)?;
        let valid = |at: &Coord| *at != hero && self.getpos_getvalid(*at) == Some(true);
        Some(squares().filter(valid).collect())
    }

    /// Whether the pending question takes `at`; `None` when it does not tell the cursor.
    // C: getpos.c gather_locs_interesting (getpos_getvalid)
    fn getpos_getvalid(&mut self, at: Coord) -> Option<bool> {
        Some(match self.pending.as_ref()? {
            PendingQuestion::Magic(q) => match q.ask {
                MagicAsk::JumpWhere { magic, .. } => self.get_valid_jump_position(at, magic),
                MagicAsk::CastWhere { .. } => self.can_center_spell_location(at),
                MagicAsk::CloudWhere { .. } => self.can_center_cloud(at),
                _ => return None,
            },
            PendingQuestion::Items(q) => match q.ask {
                ItemsAsk::PoleWhere { .. } => self.pole_may_hit(at),
                ItemsAsk::GrappleWhere { .. } => self.can_grapple_location(at),
                ItemsAsk::ExplodeWhere { .. } => self.can_center_cloud(at),
                _ => return None,
            },
            _ => return None,
        })
    }

    // C: getpos.c gather_locs_interesting
    fn is_gloc(&mut self, at: Coord, gloc: Gloc) -> bool {
        match gloc {
            Gloc::Mons => self.shows_monster(at),
            Gloc::Objs => self.shows_object(at),
            Gloc::Door => matches!(self.glyph_at(at), Shown::Cmap(sym) if is_door(sym)),
            Gloc::Explore => self.beside_unexplored(at),
            Gloc::Interesting => self.gather_locs_interesting(at),
            Gloc::Valid => match self.getpos_getvalid(at) {
                Some(valid) => valid,
                None => self.gather_locs_interesting(at),
            },
        }
    }

    /// A monster, not one she is warned of or remembers unseen, nor a long worm's tail.
    // C: part of getpos.c gather_locs_interesting, GLOC_MONS
    fn shows_monster(&self, at: Coord) -> bool {
        let tail = |m| self.arena.actors[m].coord != at;
        matches!(self.glyph_at(at), Shown::Monster(_)) && !self.m_at(at).is_some_and(tail)
    }

    /// An object that is no boulder and no rock.
    // C: part of getpos.c gather_locs_interesting, GLOC_OBJS
    fn shows_object(&self, at: Coord) -> bool {
        let stone = |otyp: Option<K>| matches!(otyp, Some(K::BOULDER | K::ROCK));
        match self.glyph_at(at) {
            Shown::Object(id) => !stone(self.otyp(id)),
            Shown::Posed(Posed::Object { otyp, .. }) => !stone(Some(K(otyp as u16))),
            _ => false,
        }
    }

    /// A door, a room's floor or a corridor beside a square she never saw.
    // C: part of getpos.c gather_locs_interesting, GLOC_EXPLORE
    fn beside_unexplored(&self, at: Coord) -> bool {
        let way = |sym| {
            is_door(sym)
                || (S_room..=S_darkroom).contains(&sym)
                || (S_corr..=S_litcorr).contains(&sym)
        };
        let unexplored = |(dx, dy): (isize, isize)| {
            crate::throw::isok(at.x as isize + dx, at.y as isize + dy).is_some_and(|c| {
                self.remembered_glyph(c).is_none()
                    && !self.level.remembered_unseen.contains(&c)
                    && self.level.seenv(c) == 0
            })
        };
        matches!(self.glyph_at(at), Shown::Cmap(sym) if way(sym))
            && [(1, 0), (-1, 0), (0, 1), (0, -1)]
                .into_iter()
                .any(unexplored)
    }
}
