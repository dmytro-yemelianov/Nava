//! What the map shows at a square, by name (C pager.c `lookat`, `do_screen_description`,
//! `add_quoted_engraving`): the second half of what `;` and `/` say. A creature is `monster`'s,
//! an object `pager`'s, the hero `myself`'s, the ground `terrain`'s.

// C's map symbol names (`cmap::S_pool`).
#![allow(non_upper_case_globals)]

use nethacked_arena::MApType;
use nethacked_core::engraving::EngravingMedium;
use nethacked_data::mondata::is_orc;
use nethacked_data::symbols::cmap::*;
use nethacked_data::symbols::MAP_SYMS;
use nethacked_dungeon::Posed;
use nethacked_i18n::{t_explain, Messages};
use nethacked_types::{Coord, Locale, Tile};

use super::describe::{Detail, Explained};
use super::terrain::altar;
use crate::detect::TER_MON;
use crate::screen::{screen_of, Cell, CellKind};
use crate::uhitm::Shown;
use crate::world::SimulationWorld;

/// What was said of a square or a symbol, and what is to be looked up of it.
pub(crate) struct Described {
    pub(super) line: String,
    /// The one thing it is, else the first that it can be (C `firstmatch`).
    pub(crate) first: String,
    /// The one thing it is, in English: the encyclopedia's key.
    pub(super) one: Option<String>,
    /// An orc stands there as itself, of whom a name may tell more.
    pub(super) orc: bool,
}

/// The ground on which an engraving is seen.
// C: engrave.h spot_shows_engravings
const SHOWS_ENGRAVINGS: [usize; 5] = [S_room, S_darkroom, S_corr, S_litcorr, S_ice];

impl SimulationWorld {
    /// The line that `;` says of `c`. A look may draw and may observe an object.
    // C: pager.c do_screen_description, looked
    pub fn screen_description(&mut self, c: Coord) -> String {
        self.describe_square(c).line
    }

    // C: pager.c do_screen_description
    pub(super) fn describe_symbol(&self, sym: char) -> Described {
        let found = Explained::of(self, sym, None);
        Described {
            line: found.render(None, self.locale),
            first: t_explain(found.first, self.locale),
            one: (found.found == 1).then(|| found.first.to_string()),
            orc: false,
        }
    }

    // C: pager.c do_screen_description
    pub(crate) fn describe_square(&mut self, c: Coord) -> Described {
        let screen = screen_of(self);
        let cell = screen.rows.get(c.y).and_then(|r| r.get(c.x));
        let Some(cell) = cell.copied() else {
            return Described {
                line: Messages::never_heard(self.locale).into(),
                first: String::new(),
                one: None,
                orc: false,
            };
        };
        let found = Explained::of(self, cell.ch, Some((c, cell)));
        let first = found.first;
        if found.found <= 1 && !found.need_to_look {
            return Described {
                line: found.render(None, self.locale),
                first: t_explain(first, self.locale),
                one: (found.found == 1).then(|| first.to_string()),
                orc: false,
            };
        }
        // the encyclopedia is English: the same look in a copy of the game gives its key
        let english = (self.locale != Locale::En).then(|| {
            let mut copy = self.clone();
            copy.locale = Locale::En;
            copy.look_named(c, cell, first).0
        });
        let (text, seen) = self.look_named(c, cell, first);
        let key = english.unwrap_or_else(|| text.clone());
        let detail = (self.quoting(c, text.clone()), seen);
        let line = found.render(Some(detail), self.locale);
        let one = Some(key).filter(|key| !key.is_empty());
        let orc = self.shows_an_orc(c);
        Described {
            line,
            first: text,
            one,
            orc,
        }
    }

    /// The symbol (`S_engroom`, `S_engrcorr`) of the engraving that C's map shows at `c`.
    // C: display.h engraving_to_glyph; engrave.h spot_shows_engravings
    pub(crate) fn shows_engraving(&self, c: Coord) -> Option<usize> {
        if !matches!(self.glyph_at(c), Shown::Cmap(sym) if SHOWS_ENGRAVINGS.contains(&sym)) {
            return None;
        }
        let saw = self.level.last_seen.get(&c)?;
        let bare = saw.object.is_none() && saw.trap.is_none();
        let hero = c == self.hero_coord() && self.canspotself();
        if hero || !bare || !saw.ground.is_some_and(|g| g.engraving) {
            return None;
        }
        Some(self.engraving_sym(c))
    }

    /// The symbol of an engraving at `c`, whatever covers it.
    // C: display.h engraving_to_glyph
    pub(crate) fn engraving_sym(&self, c: Coord) -> usize {
        match self.level.get_tile(c) {
            Tile::Corr => S_engrcorr,
            _ => S_engroom,
        }
    }

    /// The cell of the map as C draws it: an engraving there has its symbol.
    // C: display.c map_engraving
    pub(crate) fn with_engraving(&self, c: Coord, cell: Cell) -> Cell {
        let ground = matches!(cell.kind, CellKind::Terrain | CellKind::Remembered);
        let sym = ground.then(|| self.shows_engraving(c)).flatten();
        let (ch, color) = sym.map_or((cell.ch, cell.color), |sym| self.cmap_glyph(sym));
        Cell { ch, color, ..cell }
    }

    /// `lookat`'s name, else the first match; ice and barred stairs say more.
    // C: part of do_screen_description (pager.c)
    fn look_named(&mut self, c: Coord, cell: Cell, first: &'static str) -> Detail {
        let (mut text, seen) = self.lookat(c, cell);
        let is = |en: &str| text == t_explain(en, self.locale);
        if is("ice") {
            text = t_explain(self.ice_descr(c), self.locale);
        } else if is("staircase down") && self.quest_shut() {
            text = t_explain("blocked staircase down", self.locale);
        } else if text.is_empty() {
            text = t_explain(first, self.locale);
        }
        (text, seen)
    }

    /// The name with the text of the engraving that it is of.
    fn quoting(&self, c: Coord, mut name: String) -> String {
        self.add_quoted_engraving(c, &mut name, false);
        name
    }

    /// Whether `lookat` gives C the species of an orc for `do_supplemental_info`.
    // C: part of lookat (pager.c)
    fn shows_an_orc(&self, c: Coord) -> bool {
        let shown = match self.plight.uswallow {
            true => self.plight.ustuck,
            false if matches!(self.glyph_at(c), Shown::Monster(_)) => self.m_at(c),
            false => None,
        };
        let def = shown.and_then(|m| self.ruleset.monster_for_actor(&self.arena.actors[m]));
        !self.hallucination() && def.is_some_and(is_orc)
    }

    /// C `lookat`: the name of what the screen shows at `c`, and how the
    /// hero perceives a monster there (C `monbuf`).
    // C: pager.c lookat
    fn lookat(&mut self, c: Coord, cell: Cell) -> Detail {
        // `#terrain` shows the ground, whoever stands there
        let browse = self.pending_question().and_then(|q| q.browse);
        let ground = browse.as_ref().is_some_and(|view| !view.detects());
        // herself, whatever the map shows over her: a cloud, a worm's tail
        let monsters = browse.is_none_or(|view| view.ter_typ & TER_MON != 0);
        if c == self.hero_coord() && self.canspotself() && monsters {
            return (self.self_look(), String::new());
        }
        if cell.kind != CellKind::Hero && !ground {
            if let Some(looked) = self.lookat_creature(c) {
                return looked;
            }
        }
        let text = match cell.kind {
            CellKind::Terrain | CellKind::Remembered if self.shows_engraving(c).is_some() => {
                t_explain("engraving", self.locale)
            }
            CellKind::Hero => return (self.self_look(), String::new()),
            // the interior of an engulfer is `lookat_creature`'s; a ray is never in the map
            CellKind::Monster | CellKind::Warning | CellKind::Swallow | CellKind::Zap => {
                String::new()
            }
            CellKind::Object => self.look_at_object(c).unwrap_or_default(),
            CellKind::Trap => self.trap_lookat(c),
            CellKind::Terrain if ground => self.remembered_lookat(c, cell),
            CellKind::Terrain => (self.cloud_lookat(c))
                .or_else(|| self.mimic_terrain(c))
                .or_else(|| self.imagined_liquid(c, self.terrain_sym(c)))
                .unwrap_or_else(|| self.terrain_lookat(c)),
            CellKind::Remembered => self.remembered_lookat(c, cell),
            CellKind::Blank => self.blank_lookat(c),
        };
        (text, String::new())
    }

    /// What a hallucinating hero takes water, lava or ice for.
    // C: part of lookat (pager.c), waterbody_name
    fn imagined_liquid(&self, c: Coord, sym: usize) -> Option<String> {
        let liquid = [S_pool, S_water, S_lava, S_lavawall, S_ice].contains(&sym);
        if !liquid || !self.hallucination() {
            return None;
        }
        Some(self.waterbody_name(c).nom(self.locale))
    }

    /// A square never seen; under water, one that only the map of the dry land has.
    // C: part of lookat (pager.c), glyph_is_unexplored
    fn blank_lookat(&self, c: Coord) -> String {
        let en = match (self.submerged(), self.next2u(c)) {
            (true, true) => "land",
            (true, false) => "unknown",
            _ => "unexplored area",
        };
        t_explain(en, self.locale)
    }

    /// C `lookat` of the hero: the note of how she is perceived is part of
    /// the description itself, so it stands inside the parentheses.
    // C: part of lookat (pager.c)
    fn self_look(&mut self) -> String {
        let mut text = self.self_lookat();
        let seen = self.self_seen();
        if !seen.is_empty() {
            text.push_str(&Messages::seen_note(&seen, self.locale));
        }
        text
    }

    /// The map symbol a mimic shows at `c`, in sight or remembered; an altar has the
    /// god of `altarmask_at`.
    // C: part of lookat (pager.c)
    fn mimic_terrain(&self, c: Coord) -> Option<String> {
        let mon = self.actor_at(c)?;
        let (ap, sym) = self.disguise_shown(mon)?;
        let sym = (ap == MApType::Furniture).then_some(sym as usize)?;
        let en = match sym {
            S_altar => {
                let (align, high) = self.mimic_altar(mon);
                // endgame high altars are only recognizable when immediately adjacent
                match high && self.is_astral_level() && !self.next2u(c) {
                    true => "aligned high altar",
                    false => altar(align, high),
                }
            }
            _ => MAP_SYMS.get(sym)?.explain,
        };
        Some(t_explain(en, self.locale))
    }

    /// A remembered cell: named only while it still shows what is remembered.
    fn remembered_lookat(&mut self, c: Coord, cell: Cell) -> String {
        // the memory keeps the colour that the Rogue level does not show
        let memory = self.level.memory.get(&c).copied();
        let glyph = memory.filter(|g| g.0 == cell.ch);
        let shown = Some((cell.ch, cell.color));
        let is = |looked: Option<(char, u8)>| looked == glyph || looked == shown;
        if let Some(object) = self.look_at_object(c).filter(|_| glyph.is_some()) {
            object
        } else if let Some(furniture) = self.mimic_terrain(c) {
            furniture
        } else if self.marks_a_trapped_place(c) {
            self.trap_lookat(c)
        } else if let Some(sym) = self.remembered_sym(c, |drawn| is(Some(drawn))) {
            // it may have changed since
            (self.imagined_liquid(c, sym))
                .unwrap_or_else(|| self.symbol_lookat(c, self.darkened(c, sym)))
        } else if matches!(self.level.posed.get(&c), Some(Posed::Furniture(_))) {
            self.terrain_lookat(c) // furniture that a mimic left
        } else if self.seen_trap_sym(c).is_some() && is(self.trap_glyph(c)) {
            self.trap_lookat(c)
        } else if is(Some(self.terrain_glyph(c))) {
            self.terrain_lookat(c)
        } else {
            String::new()
        }
    }

    /// Adds the text of the engraving at `at` to `buf`, the name of what is looked at: where
    /// that is the engraving or the grave itself, or with `force`. Whether it did.
    // C: pager.c add_quoted_engraving
    pub(crate) fn add_quoted_engraving(&self, at: Coord, buf: &mut String, force: bool) -> bool {
        let Some(ep) = self.engr_at(at) else {
            return false;
        };
        let floorengr = *buf == t_explain("engraving", self.locale);
        let headstone = *buf == t_explain("grave", self.locale);
        if !floorengr && !headstone && !force {
            return false;
        }
        let stone = headstone || (force && ep.medium == EngravingMedium::Headstone);
        let read = ep.eread.then_some(ep.remembered_text.as_str());
        buf.push_str(&Messages::quoted_engraving(read, stone, self.locale));
        true
    }
}
