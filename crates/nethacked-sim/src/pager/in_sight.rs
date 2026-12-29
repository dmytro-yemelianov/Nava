//! `/`'s lists of what the map shows (C pager.c `look_all`, `look_traps`, `look_engrs`): the
//! monsters, the objects, the traps and the engravings near the hero or on the whole map.

// C's map symbol names (`cmap::S_grave`).
#![allow(non_upper_case_globals)]

use nethacked_data::symbols::cmap::*;
use nethacked_dungeon::{Posed, Shown as Imagined};
use nethacked_i18n::{capitalize_first, t_explain, InSight, Messages};
use nethacked_types::{Coord, COLNO, ROWNO};

use super::describe::is_trap;
use crate::events::GameEvent;
use crate::screen::{screen_of, Screen};
use crate::uhitm::Shown;
use crate::world::{say, SimulationWorld};

/// C `BOLT_LIM`: as far as "nearby" goes.
const NEARBY: usize = nethacked_types::BOLT_LIM as usize;

/// One row: where, the symbol there and what it is.
struct Row(Coord, char, String);

impl SimulationWorld {
    /// The squares of a list, a row of the map after the other.
    // C: pager.c look_region_nearby
    fn look_region_nearby(&self, nearby: bool) -> Vec<Coord> {
        let hero = self.hero_coord();
        let within = |at: usize, first: usize, end: usize| match nearby {
            true => at.saturating_sub(NEARBY).max(first)..=(at + NEARBY).min(end - 1),
            false => first..=end - 1,
        };
        let columns = within(hero.x, 1, COLNO);
        let rows = within(hero.y, 0, ROWNO);
        rows.flat_map(|y| columns.clone().map(move |x| Coord::new_unchecked(x, y)))
            .collect()
    }

    /// `/m`, `/M`, `/o` and `/O`.
    // C: pager.c look_all
    pub(crate) fn look_all(&mut self, nearby: bool, do_mons: bool, events: &mut Vec<GameEvent>) {
        let screen = screen_of(self);
        let mut found = Vec::new();
        for at in self.look_region_nearby(nearby) {
            let look = match do_mons {
                true => self.monster_in_sight(at),
                false => self.object_in_sight(at),
            };
            found.extend(look.map(|look| Row(at, symbol_at(&screen, at), look)));
        }
        let what = match do_mons {
            true => InSight::Monsters,
            false => InSight::Objects,
        };
        self.show_in_sight(what, nearby, found, events);
    }

    /// The monster, the mark of one she felt or the warning that the map shows at `at`.
    // C: part of look_all (pager.c)
    fn monster_in_sight(&mut self, at: Coord) -> Option<String> {
        if at == self.hero_coord() && self.canspotself() {
            let clouded = self.cloud_glyph_at(at).is_some();
            return (!clouded).then(|| self.self_lookat());
        }
        let shown = self.glyph_at(at);
        match shown {
            // she takes an object for a monster that is not there
            Shown::Object(_) | Shown::Posed(_) if self.m_at(at).is_none() => None,
            _ => self.lookat_creature(at).map(|(look, _)| look),
        }
    }

    /// The object that the map shows at `at`.
    // C: part of look_all (pager.c)
    fn object_in_sight(&mut self, at: Coord) -> Option<String> {
        if at == self.hero_coord() && self.canspotself() {
            return None;
        }
        let shown = self.glyph_at(at);
        let object = matches!(shown, Shown::Object(_) | Shown::Posed(Posed::Object { .. }));
        match self.imagined_at(at) {
            Some(Imagined::Monster { .. } | Imagined::Warning(_)) => None,
            _ if object => self.look_at_object(at),
            _ => None,
        }
    }

    /// `/^` and `/"`: the traps she knows of, also under what covers them.
    // C: pager.c look_traps
    pub(crate) fn look_traps(&mut self, nearby: bool, events: &mut Vec<GameEvent>) {
        let screen = screen_of(self);
        // traps that the water or the clouds move are where she sees them
        let moving = self.is_waterlevel() || self.is_airlevel();
        let mut found = Vec::new();
        for at in self.look_region_nearby(nearby) {
            let symbol = symbol_at(&screen, at);
            let hero = at == self.hero_coord() && self.canspotself();
            let shown = !hero
                && match self.glyph_at(at) {
                    Shown::Cmap(sym) => is_trap(sym),
                    _ => self.marks_a_trapped_place(at),
                };
            if shown {
                found.push(Row(at, symbol, self.trap_lookat(at)));
                continue;
            }
            let trap = self.level.traps.get(&at).filter(|t| t.tseen);
            let known = trap.filter(|_| !moving || self.couldsee(at));
            let Some(kind) = known.map(|t| t.trap_type) else {
                continue;
            };
            let name = self.trapname(kind) + &Messages::obscured_by(symbol, self.locale);
            let own = self.trap_glyph(at).map_or(symbol, |glyph| glyph.0);
            found.push(Row(at, own, name));
        }
        self.show_in_sight(InSight::Traps, nearby, found, events);
    }

    /// `` /` `` and `/|`: the engravings and the headstones she has seen.
    // C: pager.c look_engrs
    pub(crate) fn look_engrs(&mut self, nearby: bool, events: &mut Vec<GameEvent>) {
        let screen = screen_of(self);
        let mut found = Vec::new();
        for at in self.look_region_nearby(nearby) {
            if self.level.seenv(at) == 0 || self.engr_at(at).is_none() {
                continue;
            }
            let last = self.level.last_seen.get(&at).and_then(|saw| saw.ground);
            let stone = last.is_some_and(|ground| ground.sym as usize == S_grave);
            let en = if stone { "grave" } else { "engraving" };
            let mut name = t_explain(en, self.locale);
            self.add_quoted_engraving(at, &mut name, true);
            let mut look = Messages::engraving_in_list(&name, stone).to_string();
            let hero = at == self.hero_coord() && self.canspotself();
            let grave = !hero && matches!(self.glyph_at(at), Shown::Cmap(S_grave));
            let shown = grave || self.shows_engraving(at).is_some();
            if !shown {
                look += &Messages::obscured_by(symbol_at(&screen, at), self.locale);
            }
            let sym = if stone {
                S_grave
            } else {
                self.engraving_sym(at)
            };
            found.push(Row(at, self.cmap_glyph(sym).0, look));
        }
        self.show_in_sight(InSight::Engravings, nearby, found, events);
    }

    /// The window of a list, or the line that there is nothing.
    // C: part of look_all, look_traps, look_engrs (pager.c)
    fn show_in_sight(
        &mut self,
        what: InSight,
        nearby: bool,
        found: Vec<Row>,
        events: &mut Vec<GameEvent>,
    ) {
        let loc = self.locale;
        if found.is_empty() {
            return say(events, &Messages::none_in_sight(what, nearby, loc));
        }
        let cmode = match self.options.getpos.coord {
            'n' => 'm',
            told => told,
        };
        let near = nearby.then(|| match cmode {
            'c' => Messages::near_her(self.canspotself(), loc).to_string(),
            _ => self.coord_desc(self.hero_coord(), cmode),
        });
        let mut lines = vec![String::new()];
        lines.extend(found.into_iter().map(|Row(at, symbol, look)| {
            let mut place = self.coord_desc(at, cmode);
            // the commas of <x,y> line up
            if cmode == 'm' && at.y < 10 && matches!(what, InSight::Monsters | InSight::Objects) {
                place.push(' ');
            }
            let width = match cmode {
                's' => 0,
                'm' => 8,
                _ => 12,
            };
            format!("{place:>width$}  {symbol}  {look}")
        }));
        events.push(GameEvent::Page {
            title: capitalize_first(&Messages::list_in_sight(what, near.as_deref(), loc)),
            lines,
        });
    }
}

fn symbol_at(screen: &Screen, at: Coord) -> char {
    let row = screen.rows.get(at.y);
    row.and_then(|row| row.get(at.x))
        .map_or(' ', |cell| cell.ch)
}
