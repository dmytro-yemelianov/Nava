//! `#terrain`: the known map without what lies on it (C `cmd.c` `doterrain`,
//! `detect.c` `reveal_terrain`).

use nethacked_arena::MApType;
use nethacked_data::symbols::cmap::{
    S_corr, S_darkroom, S_hcdoor, S_litcorr, S_ndoor, S_room, S_stone, S_tree, S_trwall,
};
use nethacked_dungeon::Posed;
use nethacked_i18n::Messages;
use nethacked_types::Coord;

use super::{TER_FULL, TER_MAP, TER_OBJ, TER_TRP};
use crate::events::GameEvent;
use crate::question::{BrowseView, ItemsAsk};
use crate::walls::SVALL;
use crate::world::{say, SimulationWorld};

impl SimulationWorld {
    /// "View which?"; no time elapses.
    // decided: C's debug mode also lists the codes of the map and their legend: they are its
    // developers' (C's developers)
    // C: cmd.c doterrain
    pub(crate) fn doterrain(&mut self) {
        self.recalc_mapseen();
        let full = usize::from(self.discover() || self.wizard());
        let choices = &Messages::terrain_choices(self.locale)[..3 + full];
        let rows = Self::text_rows(choices.iter().map(|row| row.to_string()));
        let prompt = Messages::view_which(self.locale).into();
        self.ask_items(ItemsAsk::Terrain, prompt, rows);
    }

    /// She looks about the known map; `None`: Escape. What shows is
    /// [`Self::reveal_terrain_getglyph`]'s.
    // C: detect.c reveal_terrain
    pub(crate) fn reveal_terrain(&mut self, ter_typ: Option<u32>, events: &mut Vec<GameEvent>) {
        let Some(which) = ter_typ else {
            return;
        };
        let stunned = self.hero.afflictions.transient.stunned > 0;
        let full = which & TER_FULL != 0; // it overrides impairment
        if (self.hallucination() || stunned || self.confusion()) && !full {
            return say(events, Messages::too_disoriented(self.locale));
        }
        let _ = self.unconstrain_map();
        let (traps, objects) = (which & TER_TRP != 0, which & TER_OBJ != 0);
        let line = match full {
            true => Messages::showing_underlying_terrain(self.locale),
            false => Messages::showing_terrain(traps, objects, self.locale),
        };
        say(events, line);
        let view = BrowseView {
            ter_typ: which | TER_MAP,
            ..BrowseView::default()
        };
        self.browse_map(view, Messages::anything_of_interest(self.locale));
        self.map_redisplay();
    }

    /// The symbol and colour that `#terrain` shows at `at`: what the hero
    /// remembers without the monsters and, unless `which` keeps them, the
    /// objects and the traps.
    // C's TER_MON is of no menu here
    // C: detect.c reveal_terrain_getglyph
    pub fn reveal_terrain_getglyph(&self, at: Coord, which: u32) -> (char, u8) {
        if which & TER_FULL != 0 {
            let sym = self.terrain_sym_from(at, SVALL);
            return self.undarkened(self.ground_glyph(sym, at));
        }
        let (keep_traps, keep_objs) = (which & TER_TRP != 0, which & TER_OBJ != 0);
        let saw = self.level.last_seen.get(&at);
        let posed = self.level.posed.get(&at);
        let unseen = self.level.remembered_unseen.contains(&at);
        let object = saw.is_some_and(|saw| saw.object.is_some())
            || matches!(posed, Some(Posed::Object { .. }));
        let remembered = self.remembered_glyph(at);
        if keep_objs && object && !unseen {
            return remembered.unwrap_or(self.cmap_glyph(S_stone));
        }
        let region = self.visible_region_at(at).filter(|_| keep_traps);
        if let Some(trap) = self.trap_glyph(at).filter(|_| keep_traps) {
            if !self.covers_traps(at) || region.is_some() {
                return trap;
            }
        }
        if let Some(region) = region {
            return self.show_region(region);
        }
        let marked = self.shown_trap_sym(at).filter(|_| posed.is_some());
        if let Some(sym) = marked.filter(|_| keep_traps) {
            return self.cmap_glyph(sym);
        }
        let seen = match self.level.flags.hero_memory {
            true => self.level.seenv(at) != 0,
            false => self.cansee(at),
        };
        let covered = object || unseen || marked.is_some() || self.visible_region_at(at).is_some();
        if !covered && self.level.flags.hero_memory {
            if let Some(glyph) = remembered {
                return self.undarkened(glyph);
            }
        }
        if !seen {
            let bare = match self.level.flags.arboreal {
                true => S_tree,
                false => S_stone,
            };
            return self.cmap_glyph(bare);
        }
        let mimic = self.m_at(at).filter(|m| *m != self.player_id);
        let plays = |m: &_| self.arena.actors[*m].mon.m_ap_type == MApType::Furniture;
        if let Some(glyph) = mimic.filter(plays).and_then(|m| self.disguise_glyph(m)) {
            return glyph;
        }
        self.undarkened(self.ground_last_seen(at))
    }

    /// The terrain that she last saw at `at`, which may have changed since.
    // C: part of detect.c reveal_terrain_getglyph
    fn ground_last_seen(&self, at: Coord) -> (char, u8) {
        // C compares the types: the sides and the doors of one have many symbols
        let kind = |sym: usize| match sym {
            S_stone..=S_trwall => S_stone,
            S_ndoor..=S_hcdoor => S_ndoor,
            sym if sym == S_darkroom => S_room,
            sym if sym == S_litcorr => S_corr,
            sym => sym,
        };
        match self.lastseen_sym(at) {
            Some(sym) if kind(sym) != kind(self.terrain_sym(at)) => self.cmap_glyph(sym),
            _ => self.terrain_glyph(at),
        }
    }

    /// A dark room and a lit corridor show as any other.
    // C: part of detect.c reveal_terrain_getglyph
    fn undarkened(&self, glyph: (char, u8)) -> (char, u8) {
        for (from, to) in [(S_darkroom, S_room), (S_litcorr, S_corr)] {
            if glyph == self.cmap_glyph(from) {
                return self.cmap_glyph(to);
            }
        }
        glyph
    }
}
