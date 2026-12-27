//! What a symbol can be, in C's order (C pager.c `do_screen_description`, `add_cmap_descr`,
//! `append_str`): the first half of what `;` and `/` say.

// Patterns match C's map symbol names (`cmap::S_pool`).
#![allow(non_upper_case_globals)]

use nethacked_data::symbols::cmap::*;
use nethacked_data::symbols::{MAP_SYMS, MONSTER_CLASS_SYMS, OBJECT_CLASS_SYMS};
use nethacked_data::{ItemKindId as K, RaceId};

use nethacked_i18n::{an, t_explain, Messages, WaterPlace};
use nethacked_types::{Coord, ItemClass, Locale, Tile, TrapType};

use super::ObjGlyph;
use crate::detect::{TER_DETECT, TER_MAP, TER_MON, TER_OBJ};
use crate::screen::{Cell, CellKind};
use crate::world::SimulationWorld;

const INTERIOR: &str = "the interior of a monster";
const UNRECONNOITERED: &str = "unreconnoitered";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Article {
    Bare,
    A,
    The,
}

/// One explanation in C's list, with the article C gives it.
#[derive(Debug, Clone, Copy)]
struct Part {
    en: &'static str,
    article: Article,
}

impl Part {
    fn new(en: &'static str, article: Article) -> Self {
        Self { en, article }
    }

    fn text(self, loc: Locale) -> String {
        match (loc, self.article) {
            (Locale::En, Article::A) => an(self.en),
            (Locale::En, Article::The) => format!("the {}", self.en),
            _ => t_explain(self.en, loc),
        }
    }
}

/// C `do_screen_description`: what a symbol can be, in C's order.
pub(super) struct Explained {
    sym: char,
    /// The square looked at, and what the map shows there; `None` for a typed symbol.
    looked: Option<(Coord, Cell)>,
    /// C `iflags.terrainmode`.
    terrainmode: u32,
    /// C `EDetect_monsters & I_SPECIAL`: active clairvoyance.
    senses: bool,
    parts: Vec<Part>,
    /// The first match without its article (C `firstmatch`).
    pub(super) first: &'static str,
    pub(super) found: usize,
    pub(super) need_to_look: bool,
    hit_trap: bool,
    /// A warning hides a boulder.
    boulder: bool,
}

/// What `lookat` adds to the list: the name, and how the hero perceives it.
pub(super) type Detail = (String, String);

impl Explained {
    pub(super) fn of(w: &SimulationWorld, sym: char, looked: Option<(Coord, Cell)>) -> Self {
        let browse = w.pending_question().and_then(|q| q.browse);
        let browse = browse.as_ref();
        let mut e = Self {
            sym,
            looked,
            terrainmode: looked.and(browse).map_or(0, |view| view.ter_typ),
            senses: looked.and(browse).is_some_and(|view| view.senses_monsters),
            parts: Vec::new(),
            first: "",
            found: 0,
            need_to_look: false,
            hit_trap: false,
            boulder: false,
        };
        if e.unreconnoitered(w) {
            e.count(Part::new(UNRECONNOITERED, Article::Bare));
            return e;
        }
        if looked.is_some() && is_swallow_sym(sym) {
            e.count(Part::new(INTERIOR, Article::Bare));
            e.need_to_look = true; // for specific monster type
        }
        if e.shows(TER_MON) {
            e.monsters(w);
        }
        let venom = e.shows(TER_OBJ) && e.objects(w);
        e.unseen(w);
        e.map_symbols(w);
        e.warnings(w);
        if venom && e.found < 2 {
            let venom = (OBJECT_CLASS_SYMS.iter()).find(|o| o.class == ItemClass::Venom);
            e.count(Part::new(venom.map_or("", |o| o.explain), Article::A));
        }
        e
    }

    fn shows(&self, layer: u32) -> bool {
        self.terrainmode == 0 || self.terrainmode & layer != 0
    }

    /// Whether the hero cannot tell what is at the square: she is swallowed or under water
    /// and it is not next to her, or a detection left it blank.
    fn unreconnoitered(&self, w: &SimulationWorld) -> bool {
        let Some((at, cell)) = self.looked else {
            return false;
        };
        ((w.plight.uswallow || w.submerged()) && !w.next2u(at))
            || (self.terrainmode & (TER_DETECT | TER_MAP) == TER_DETECT
                && cell.kind == CellKind::Blank)
    }

    /// C's first match, or `append_str` unless the text is already there;
    /// adds what it added to `found`.
    // C: pager.c append_str
    fn count(&mut self, part: Part) {
        self.found += self.add(part);
    }

    fn add(&mut self, part: Part) -> usize {
        if self.parts.is_empty() {
            self.first = part.en;
            self.parts.push(part);
            return 1;
        }
        let new = part.text(Locale::En).to_lowercase();
        if self.english().to_lowercase().contains(&new) {
            return 0;
        }
        self.parts.push(part);
        1
    }

    fn english(&self) -> String {
        let texts: Vec<String> = self.parts.iter().map(|p| p.text(Locale::En)).collect();
        texts.join(" or ")
    }

    /// The classes of monsters, and "or you" of a hero whom `@` does not suggest.
    fn monsters(&mut self, w: &SimulationWorld) {
        let sym = self.sym;
        let classes = MONSTER_CLASS_SYMS.iter().filter(|m| m.class != "invisible");
        for m in classes.filter(|m| m.symbol == sym && !m.explain.is_empty()) {
            self.need_to_look = true;
            self.count(Part::new(m.explain, Article::A));
        }
        let hers = match self.looked {
            Some((at, _)) => at == w.hero_coord(),
            None => !w.options.showrace,
        };
        let at_sign = matches!(w.hero_race, RaceId::Human | RaceId::Elf);
        if sym == '@' && hers && !at_sign && !w.hero.upolyd() {
            self.count(Part::new("you", Article::Bare));
        }
    }

    /// Object classes after C's `ILLEGAL_OBJECT`. True if venom was skipped on the
    /// map: C adds it back at the end if little else fits.
    fn objects(&mut self, w: &SimulationWorld) -> bool {
        let (sym, looked, mut venom) = (self.sym, self.looked, false);
        let statue = looked.is_some_and(|(at, _)| w.shows_a_statue(at));
        // C: the level's symbols for a square, the default ones for a typed one
        let shown = OBJECT_CLASS_SYMS.iter().skip(1);
        for o in shown.filter(|o| match (looked, o.class) {
            // a statue is shown as the monster it depicts
            (Some(_), ItemClass::Rock) if statue => true,
            (Some(_), class) => w.class_symbol(class) == sym,
            (None, ItemClass::Rock) => w.options.boulder.unwrap_or(o.symbol) == sym,
            (None, _) => o.symbol == sym,
        }) {
            self.need_to_look = true;
            match o.class {
                ItemClass::Venom if looked.is_some() => venom = true,
                ItemClass::Rock if statue => self.count(Part::new("statue", Article::A)),
                ItemClass::Rock => self.count(Part::new("boulder", Article::A)),
                _ => self.count(Part::new(o.explain, Article::A)),
            }
        }
        venom
    }

    /// The mark of an unseen monster, and the squares never seen.
    fn unseen(&mut self, w: &SimulationWorld) {
        if self.sym == 'I' {
            let mark = match self.senses || w.blind() {
                true => "unseen creature",
                false => "remembered, unseen, creature",
            };
            self.count(Part::new(mark, Article::A));
        }
        if self.looked.is_some() && self.sym == ' ' {
            self.count(Part::new("dark part of a room", Article::The));
            let blank = match w.submerged() {
                true => "land",
                false => "unexplored",
            };
            self.count(Part::new(blank, Article::Bare));
        }
    }

    fn map_symbols(&mut self, w: &SimulationWorld) {
        for i in 0..MAP_SYMS.len() {
            // C does water, then lava, then wall of lava.
            let alt = match i {
                S_lava => S_water,
                S_lavawall => S_lava,
                S_water => S_lavawall,
                _ => i,
            };
            let x = MAP_SYMS[alt].explain;
            let symbol = match self.looked {
                Some(_) => w.cmap_glyph(alt).0,
                None => MAP_SYMS[alt].symbol,
            };
            if x.is_empty() || symbol != self.sym {
                continue;
            }
            let article = if x.contains(" of a room") {
                Article::The
            } else if alt == S_stone || x == "air" || x == "land" {
                Article::Bare
            } else {
                Article::A
            };
            self.found = self.cmap_descr(w, alt, false, Part::new(x, article));
            if alt == S_pool {
                self.cmap_descr(w, alt, true, Part::new("moat", Article::A));
                self.need_to_look = true;
            }
            let look = [S_altar, S_engroom, S_engrcorr, S_grave].contains(&alt);
            let liquid = [S_water, S_lava, S_lavawall, S_ice].contains(&alt);
            let imagined = liquid && w.hallucination() && w.game_end().is_none();
            self.need_to_look |= look || imagined || is_trap(alt);
        }
    }

    // C: pager.c add_cmap_descr
    fn cmap_descr(&mut self, w: &SimulationWorld, idx: usize, moat: bool, part: Part) -> usize {
        let part = self.water_name(w, idx, moat, part);
        let vibrates = idx == S_vibrating_square;
        let trap = is_trap(idx) && !vibrates;
        if self.found == 0 {
            self.hit_trap |= trap;
            self.add(match trap {
                true => Part::new("trap", Article::A),
                false => part,
            });
            self.first = part.en;
            return 1;
        }
        let drawbridge = (S_vodbridge..=S_hcdbridge).contains(&idx);
        // no vibrating square outside of Gehennom unless this happens to be one
        let here = || self.looked.is_some_and(|(at, _)| w.shows_vibrating(at));
        if (self.hit_trap && is_trap(idx))
            || (self.found >= 3 && drawbridge)
            || (vibrates && !w.inhell() && !here())
        {
            return self.found;
        }
        self.hit_trap |= trap;
        self.found + self.add(part)
    }

    /// `add_cmap_descr`'s names of water, lava and ice: C's `waterbody_name`
    /// on the map, shortened and bare; `defsyms[]` "water" by symbol.
    fn water_name(&self, w: &SimulationWorld, idx: usize, moat: bool, part: Part) -> Part {
        if self.looked.is_none() {
            let en = match (part.en, idx) {
                ("water", S_pool) => "pool of water",
                ("water", S_water) if w.is_waterlevel() => "limitless water",
                ("water", S_water) => "wall of water",
                (en, _) => en,
            };
            return Part::new(en, part.article);
        }
        // overriding the terrain with what we're matching
        let tile = match idx {
            S_pool if moat => Tile::Moat,
            S_pool => return Part::new("pool", Article::Bare),
            S_water => Tile::Water,
            S_lava => return Part::new("lava", Article::Bare),
            S_lavawall => Tile::LavaWall,
            S_ice => return Part::new("ice", Article::Bare),
            _ => return part,
        };
        match w.waterbody_of(&tile) {
            WaterPlace::Pond => Part::new("pond", Article::A),
            other => Part::new(other.plain(), Article::Bare),
        }
    }

    /// The digits of warning; a boulder under one is told too.
    fn warnings(&mut self, w: &SimulationWorld) {
        let Some(level) = self.sym.to_digit(10).filter(|n| (1..=5).contains(n)) else {
            return;
        };
        let explain = Messages::warning_explain(level, Locale::En);
        self.count(Part::new(explain, Article::Bare));
        let at = self.looked.map(|(at, _)| at);
        self.boulder = at.is_some_and(|at| w.sobj_at(K::BOULDER, at));
    }

    /// C `do_look`'s line: the symbol, eight spaces, the list (or "can be
    /// many things"), then `detail` (what `lookat` names, else the first
    /// match) in parentheses, and how the hero perceives a monster.
    pub(super) fn render(&self, detail: Option<Detail>, loc: Locale) -> String {
        if self.found == 0 {
            return Messages::never_heard(loc).into();
        }
        let body = if self.found > 4 {
            Messages::many_things(loc).to_string()
        } else {
            let texts: Vec<String> = self.parts.iter().map(|p| p.text(loc)).collect();
            let hidden = match self.boulder {
                true => Messages::with_a_boulder(loc),
                false => "",
            };
            texts.join(Messages::look_or(loc)) + hidden
        };
        let mut line = format!("{}        {body}", self.sym);
        let Some((text, seen)) = detail else {
            return line;
        };
        if !text.is_empty() {
            line.push_str(&format!(" ({text})"));
        }
        if !seen.is_empty() {
            line.push_str(&Messages::seen_note(&seen, loc));
        }
        line
    }
}

/// C `is_cmap_trap`.
pub(super) fn is_trap(idx: usize) -> bool {
    (S_arrow_trap..=S_trapped_chest).contains(&idx)
}

/// C `is_swallow_sym(c)`: one of the symbols of a stomach.
// C: pager.c is_swallow_sym
fn is_swallow_sym(c: char) -> bool {
    (S_sw_tl..=S_sw_br).any(|sym| MAP_SYMS[sym].symbol == c)
}

impl SimulationWorld {
    /// C `Underwater && !Is_waterlevel(&u.uz)`.
    // C: part of pager.c do_screen_description
    pub fn submerged(&self) -> bool {
        self.plight.uinwater && !self.is_waterlevel()
    }

    fn shows_a_statue(&self, at: Coord) -> bool {
        match self.object_glyph_at(at) {
            Some(ObjGlyph::Of(id)) => self.otyp(id) == Some(K::STATUE),
            Some(ObjGlyph::Type(otyp, _)) => otyp.kind() == Some(K::STATUE),
            _ => false,
        }
    }

    fn shows_vibrating(&self, at: Coord) -> bool {
        self.trap_at(at) == Some(TrapType::VibratingSquare) && self.seen_trap_sym(at).is_some()
    }
}
