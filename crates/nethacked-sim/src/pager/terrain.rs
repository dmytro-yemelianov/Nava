//! What the far look names at a square that is no object and no monster: a
//! trap, the terrain (C pager.c `lookat`, `trap_description`). `look_here` and the agent's look ask here.

use nethacked_data::symbols::cmap::{
    S_altar, S_cloud, S_ice, S_lava, S_lavawall, S_ndoor, S_poisoncloud, S_pool, S_stone,
    S_trapped_chest, S_trapped_door, S_water,
};
use nethacked_data::symbols::MAP_SYMS;
use nethacked_dungeon::Posed;
use nethacked_i18n::{t_explain, Messages};
use nethacked_types::{Alignment, Coord, DoorState, Tile, TrapType};

use super::describe::is_trap;
use crate::detect::ttyp_of;
use crate::world::SimulationWorld;

impl SimulationWorld {
    /// The trap the hero has seen at `c`, or the trapped door or chest that
    /// the map shows there; "" if none.
    // C: pager.c trap_description
    pub fn trap_lookat(&mut self, c: Coord) -> String {
        let marked = self
            .shown_trap_sym(c)
            .filter(|_| self.marks_a_trapped_place(c));
        match marked.or_else(|| self.seen_trap_sym(c)) {
            Some(sym) => self.trap_description(sym, c),
            None => String::new(),
        }
    }

    /// The trap that the map shows at `c` as the symbol `sym`.
    // C: pager.c trap_description
    pub(super) fn trap_description(&mut self, sym: usize, c: Coord) -> String {
        let tnum = ttyp_of(sym);
        let sym = if self.trapped_chest_at(tnum, c) {
            S_trapped_chest // might actually be a large box
        } else if self.trapped_door_at(tnum, c) {
            S_trapped_door
        } else {
            let name = match TrapType::from_ttyp(tnum as i32) {
                Some(kind) => self.trapname(kind),
                None => MAP_SYMS[sym].explain.into(),
            };
            return t_explain(&name, self.locale);
        };
        t_explain(MAP_SYMS[sym].explain, self.locale)
    }

    /// C `lookat` for the map symbol of the terrain at `c`.
    // C: pager.c lookat
    pub fn terrain_lookat(&self, c: Coord) -> String {
        if let Some(Posed::Furniture(sym)) = self.remembered_pose(c) {
            // a mimic's altar that is not there has no god (altarmask_at)
            let sym = sym as usize;
            let en = if sym == S_altar {
                altar(Alignment::Unaligned, false)
            } else {
                MAP_SYMS[sym].explain
            };
            return t_explain(en, self.locale);
        }
        self.ground_lookat(c, self.darkened(c, self.terrain_sym(c)))
    }

    /// C `lookat` for the map symbol `sym`, a trap's too, that the map shows at `c`.
    // C: pager.c lookat
    pub(super) fn symbol_lookat(&mut self, c: Coord, sym: usize) -> String {
        match is_trap(sym) {
            true => self.trap_description(sym, c),
            false => self.ground_lookat(c, sym),
        }
    }

    /// The name of the ground that the map shows at `c` as `sym`. As in C, the god of an altar
    /// (none if it is gone), a broken door and the kind of a liquid are those of the square now.
    // C: part of lookat (pager.c)
    fn ground_lookat(&self, c: Coord, sym: usize) -> String {
        if sym == S_ndoor && self.is_drawbridge_wall(c).is_some() {
            return Messages::portcullis(self.locale).into();
        }
        let tile = self.level.get_tile(c);
        let en = match tile {
            _ if sym == S_altar => match tile.altar_of() {
                // endgame high altars are only recognizable when immediately adjacent
                Some((_, true)) if self.is_astral_level() && !self.next2u(c) => {
                    "aligned high altar"
                }
                Some((align, high)) => altar(align, high),
                None => altar(Alignment::Unaligned, false),
            },
            Tile::Door { state, .. } if sym == S_ndoor && *state == DoorState::Broken => {
                "broken door"
            }
            _ if sym == S_stone && self.level.seenv(c) == 0 => "unexplored",
            _ if sym == S_cloud => self.cloud_words(),
            _ if [S_pool, S_water, S_lava, S_lavawall, S_ice].contains(&sym) => {
                match self.true_waterbody(c).en() {
                    std::borrow::Cow::Borrowed(name) => name,
                    std::borrow::Cow::Owned(_) => "water", // only an imagined one
                }
            }
            _ => MAP_SYMS[sym].explain,
        };
        t_explain(en, self.locale)
    }

    /// C `lookat` for a cloud of gas that hides what is at `c`, a square in sight.
    // C: pager.c lookat
    pub fn cloud_lookat(&self, c: Coord) -> Option<String> {
        self.shown_region(c)?;
        let en = match self.cloud_at(c)? {
            true => MAP_SYMS[S_poisoncloud].explain,
            false => self.cloud_words(),
        };
        Some(t_explain(en, self.locale))
    }

    /// C `lookat` for `S_cloud`.
    // C: part of pager.c lookat
    fn cloud_words(&self) -> &'static str {
        if self.is_airlevel() {
            "cloudy area"
        } else {
            "fog/vapor cloud"
        }
    }

    /// C `Is_astralevel(&u.uz)`.
    // C: dungeon.h Is_astralevel
    pub(crate) fn is_astral_level(&self) -> bool {
        self.at_level(self.dungeon.topology.astral_level)
    }

    /// C `next2u(x, y)`: the hero's square and those about it.
    // C: you.h next2u
    pub(super) fn next2u(&self, c: Coord) -> bool {
        let hero = self.hero_coord();
        c == hero || c.is_adjacent(hero)
    }
}

/// C `lookat` "%s %saltar" with `align_str`.
pub(super) fn altar(align: Alignment, high: bool) -> &'static str {
    match (align, high) {
        (Alignment::Lawful, false) => "lawful altar",
        (Alignment::Neutral, false) => "neutral altar",
        (Alignment::Chaotic, false) => "chaotic altar",
        (Alignment::Unaligned, false) => "unaligned altar",
        (Alignment::Lawful, true) => "lawful high altar",
        (Alignment::Neutral, true) => "neutral high altar",
        (Alignment::Chaotic, true) => "chaotic high altar",
        (Alignment::Unaligned, true) => "unaligned high altar",
    }
}
