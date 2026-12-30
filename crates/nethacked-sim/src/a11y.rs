//! C's `a11y`: the options that put the map in words, for one who does not see it.
//! `accessiblemsg` puts the place before a line, `mention_map` tells what comes into view.

// C's map symbol names (`cmap::S_stone`).
#![allow(non_upper_case_globals)]

use nethacked_arena::{ActorId, DLevel};
use nethacked_data::symbols::cmap::*;
use nethacked_types::{Coord, COLNO, ROWNO};

use crate::events::GameEvent;
use crate::screen::{screen_of, CellKind, Screen};
use crate::uhitm::Shown;
use crate::world::{say, SimulationWorld};

/// The map as it was last told of, with `mention_map`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapTold {
    level: DLevel,
    screen: Screen,
}

impl SimulationWorld {
    /// `line` with the place `at` before it.
    // C: part of vpline (pline.c)
    pub(crate) fn with_place(&self, at: Coord, line: &str) -> String {
        format!("{}: {line}", self.told_place(at, 'f'))
    }

    /// A line of what happens at `at`; the option `accessiblemsg` says where.
    // C: pline.c pline_xy, set_msg_xy
    pub(crate) fn say_at(&mut self, events: &mut Vec<GameEvent>, at: Coord, line: &str) {
        // C: isok, else the line is said as it is
        let line = match self.options.accessiblemsg && at.x > 0 {
            true => self.with_place(at, line),
            false => line.to_string(),
        };
        say(events, &line);
        if at.x > 0 {
            self.moveloop.placed.push((at, line));
        }
    }

    /// A line of what happens next to the hero in the direction `(dx, dy)`.
    // C: pline.c pline_dir, set_msg_dir
    pub(crate) fn say_dir(
        &mut self,
        events: &mut Vec<GameEvent>,
        (dx, dy): (i32, i32),
        line: &str,
    ) {
        let hero = self.hero_coord();
        let (x, y) = (hero.x as i32 + dx, hero.y as i32 + dy);
        match (x > 0 && x < COLNO as i32) && (y >= 0 && y < ROWNO as i32) {
            true => self.say_at(events, Coord::new_unchecked(x as usize, y as usize), line),
            false => say(events, line),
        }
    }

    /// A line of what `mon` does, said where it is.
    // C: pline.c pline_mon
    pub(crate) fn say_of(&mut self, events: &mut Vec<GameEvent>, mon: ActorId, line: &str) {
        match mon == self.player_id {
            true => say(events, line),
            false => self.say_at(events, self.arena.actors[mon].coord, line),
        }
    }

    /// The first line said since `events` held `from` events, told at `at`: C's
    /// `set_msg_xy` before a function that says the line.
    // C: pline.c set_msg_xy
    pub(crate) fn place_line_from(&self, events: &mut [GameEvent], from: usize, at: Coord) {
        if !self.options.accessiblemsg || at.x == 0 {
            return;
        }
        let new = events.iter_mut().skip(from);
        let line = new.filter_map(|e| match e {
            GameEvent::LogMessage { text } => Some(text),
            _ => None,
        });
        if let Some(text) = line.into_iter().next() {
            *text = self.with_place(at, text);
        }
    }

    /// The end of C's `newgame`, once the player is welcomed: with `mention_map` the hero
    /// looks around, else she notices the monsters in sight.
    // C: part of newgame (allmain.c)
    pub(crate) fn first_look(&mut self, events: &mut Vec<GameEvent>) {
        if !std::mem::take(&mut self.moveloop.new_game) {
            return;
        }
        match self.options.mention_map {
            true => self.dolookaround(events),
            false => self.notice_all_mons(true, events),
        }
    }

    /// Before a command: the map it can change.
    pub(crate) fn note_the_map(&mut self) {
        if !self.options.mention_map {
            self.moveloop.map_told = None;
            return;
        }
        let level = self.u_uz();
        let noted = &self.moveloop.map_told;
        if self.pending.is_none() && noted.as_ref().is_none_or(|told| told.level != level) {
            let screen = screen_of(self);
            self.moveloop.map_told = Some(MapTold { level, screen });
        }
    }

    /// `mention_map`: what came into view on the map since it was noted. A level she comes to
    /// is drawn whole and not told.
    // decided: C tells a square as it draws it, within the command: the terminal, which each
    // frontend draws once a step
    // C: part of show_glyph (display.c)
    pub(crate) fn tell_map_changes(&mut self, events: &mut Vec<GameEvent>) {
        // the map of `#terrain` is C's `docrt`, and it waits with its question
        if self.pending.is_some() || self.arena.actors[self.player_id].hp == 0 {
            return;
        }
        let level = self.u_uz();
        let noted = self.moveloop.map_told.take();
        let Some(told) = noted.filter(|told| told.level == level) else {
            return;
        };
        let screen = screen_of(self);
        let mut lines = Vec::new();
        let changed = told.screen.rows.iter().zip(&screen.rows).enumerate();
        for (y, (old, new)) in changed {
            for (x, (old, new)) in old.iter().zip(new).enumerate() {
                let same = (old.ch, old.color) == (new.ch, new.color);
                let at = Coord::new_unchecked(x, y);
                if !same && self.mentions(at, old.kind) {
                    let what = self.first_match(at);
                    say(&mut lines, &self.with_place(at, &format!("{what}.")));
                }
            }
        }
        self.moveloop.map_told = Some(MapTold { level, screen });
        self.record_events(&lines);
        events.append(&mut lines);
    }

    /// Whether the change of a square that showed `old` is told.
    // C: part of show_glyph (display.c)
    fn mentions(&self, at: Coord, old: CellKind) -> bool {
        if old == CellKind::Monster || at == self.hero_coord() {
            return false;
        }
        match self.glyph_at(at) {
            Shown::Unexplored => false,
            Shown::Cmap(sym) if (S_upstair..=S_fountain).contains(&sym) => true,
            Shown::Cmap(sym) => {
                let wall = (S_stone..=S_trwall).contains(&sym);
                let room = (S_room..=S_darkroom).contains(&sym);
                old == CellKind::Blank && !wall && !room
            }
            // `spot_monsters` tells of it
            Shown::Monster(_) if self.options.spot_monsters => false,
            _ => old == CellKind::Blank,
        }
    }

    /// What the map shows at `at`, in the words of a look (C `firstmatch`).
    pub fn first_match(&mut self, at: Coord) -> String {
        self.describe_square(at).first
    }
}
