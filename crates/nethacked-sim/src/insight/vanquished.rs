//! The vanquished and the genocided: their orders, the menu of the orders and
//! the two pages, which the commands, the end of the game and its dump share.

use std::cmp::Ordering;

use nethacked_data::achievements::VANQ_ORDERS;
use nethacked_data::mondata::{is_rider, type_is_pname, unique_corpstat};
use nethacked_data::symbols::{MonsterClassSym, MONSTER_CLASS_SYMS};
use nethacked_data::{MonsterDef, MonsterSpeciesId as M};
use nethacked_i18n::declension::counted_form;
use nethacked_i18n::{an, capitalize_first, makeplural, t_explain, t_monster, Messages};
use nethacked_types::Locale;

use crate::events::GameEvent;
use crate::mkobj::species::Mndx;
use crate::mvitals::{G_EXTINCT, G_GENOD};
use crate::question::{PagesAsk, PagesQuestion, PendingQuestion, QuestionRow};
use crate::world::{say, SimulationWorld};

/// C `enum vanq_order_modes` (hack.h) but for the default, by level.
const VANQ_MSTR_MNDX: u8 = 1;
const VANQ_ALPHA_SEP: u8 = 2;
const VANQ_ALPHA_MIX: u8 = 3;
const VANQ_MCLS_HTOL: u8 = 4;
const VANQ_MCLS_LTOH: u8 = 5;
const VANQ_COUNT_H_L: u8 = 6;
const VANQ_COUNT_L_H: u8 = 7;

/// The classes after the letters, in the order of these pages, which is not
/// that of `mons[]`: lizards, sea monsters, golems, ghosts, demons, humans.
const PUNCT_CLASSES: [char; 6] = [':', ';', '\'', ' ', '&', '@'];

/// High priests aren't unique but are flagged as such to simplify something.
// C: insight.c UniqCritterIndx
fn uniq_critter(def: &MonsterDef) -> bool {
    unique_corpstat(def) && def.id != Some(M::HIGH_CLERIC)
}

/// The class of `glyph` and its place in an order by class.
// C: part of insight.c vanqsort_cmp
fn class_of(glyph: char) -> (usize, Option<&'static MonsterClassSym>) {
    let at = MONSTER_CLASS_SYMS.iter().position(|c| c.symbol == glyph);
    let punct = PUNCT_CLASSES.iter().position(|c| *c == glyph);
    let rank = match punct {
        Some(i) => MONSTER_CLASS_SYMS.len() + i,
        None => at.unwrap_or(0),
    };
    (rank, at.map(|i| &MONSTER_CLASS_SYMS[i]))
}

fn by_class(mode: u8) -> bool {
    matches!(mode, VANQ_MCLS_HTOL | VANQ_MCLS_LTOH)
}

/// The spaces that line a name up with a count of three digits.
// C: part of insight.c list_vanquished
fn indent(line: &str) -> usize {
    let lower = line.to_lowercase();
    let digit = line.chars().nth(2).is_some_and(|c| c.is_ascii_digit());
    match () {
        // typed: C tests the printed article (insight.c:2910)
        () if lower.starts_with("the ") => 0,
        // typed: C tests the printed article (insight.c:2910)
        () if lower.starts_with("an ") => 1,
        // typed: C tests the printed article (insight.c:2910)
        () if lower.starts_with("a ") => 2,
        () if !digit => 4,
        () => 0,
    }
}

impl SimulationWorld {
    // C: insight.c vanqsort_cmp
    fn vanqsort_cmp(&self, mode: u8, indx1: Mndx, indx2: Mndx) -> Ordering {
        let mons = &self.ruleset.monsters;
        let (mon1, mon2) = (&mons[indx1], &mons[indx2]);
        let names = || {
            let name = |m| self.neutral_name(m).to_ascii_lowercase();
            name(indx1).cmp(&name(indx2))
        };
        let high_to_low = || mon2.level.cmp(&mon1.level);
        let count = || self.died(indx2).cmp(&self.died(indx1));
        let res = match mode {
            VANQ_MSTR_MNDX => mon2.difficulty.cmp(&mon1.difficulty),
            VANQ_ALPHA_SEP => uniq_critter(mon2).cmp(&uniq_critter(mon1)).then_with(names),
            VANQ_ALPHA_MIX => names(),
            VANQ_MCLS_HTOL | VANQ_MCLS_LTOH => {
                let class = class_of(mon1.glyph).0.cmp(&class_of(mon2.glyph).0);
                // Riders are in the class of major demons, and come before them
                let class = class.then(is_rider(mon2).cmp(&is_rider(mon1)));
                class.then(match mode {
                    VANQ_MCLS_HTOL => high_to_low(),
                    _ => high_to_low().reverse(),
                })
            }
            VANQ_COUNT_H_L => count(),
            VANQ_COUNT_L_H => count().reverse(),
            _ => high_to_low(),
        };
        // tiebreaker: internal mons[] index
        res.then(indx1.cmp(&indx2))
    }

    /// C `mvitals[mndx].died`.
    fn died(&self, mndx: Mndx) -> u8 {
        let id = self.ruleset.monsters[mndx].id;
        let died = id.and_then(|id| self.ending.died.get(&id));
        died.copied().unwrap_or(0)
    }

    /// The menu of the orders: its question, and each row with its mode. The
    /// two uppercase orders are left out, and for genocided types the two
    /// that count.
    // C: part of insight.c set_vanq_order
    pub fn vanq_order_menu(&self, for_vanq: bool) -> (&'static str, Vec<(u8, char, &'static str)>) {
        let offered = |mode: u8| match mode {
            VANQ_ALPHA_MIX | VANQ_MCLS_HTOL => false,
            VANQ_COUNT_H_L | VANQ_COUNT_L_H => for_vanq,
            _ => true,
        };
        let orders = (0u8..).zip(VANQ_ORDERS).filter(|(mode, _)| offered(*mode));
        let row = |(mode, (letter, _, long)): (u8, &(char, &str, &'static str))| {
            // unique monsters can't be genocided
            let en = match mode {
                VANQ_ALPHA_SEP if !for_vanq => "alphabetically",
                _ => long,
            };
            (mode, *letter, Messages::vanq_order(en, self.locale))
        };
        let prompt = Messages::vanq_order_prompt(for_vanq, self.locale);
        (prompt, orders.map(row).collect())
    }

    /// Asks for the order; [`Self::order_chosen`] goes on with the page.
    // the order in use is marked by the frontends, which see it in the options
    // C: insight.c set_vanq_order
    pub fn set_vanq_order(&mut self, for_vanq: bool) {
        let (prompt, menu) = self.vanq_order_menu(for_vanq);
        let modes = menu.iter().map(|row| row.0).collect();
        let rows = menu.into_iter().map(|(_, letter, text)| QuestionRow {
            item: Default::default(),
            letter,
            text: text.to_string(),
        });
        self.pending = Some(PendingQuestion::Pages(PagesQuestion {
            ask: PagesAsk::SortOrder { modes },
            prompt: prompt.to_string(),
            rows: rows.collect(),
        }));
    }

    /// The menu of `modes` is closed; `picks` are its rows, `None` an escape.
    /// The preselected entry is skipped for a second pick.
    // C: part of insight.c set_vanq_order, list_vanquished, list_genocided
    pub(crate) fn order_chosen(
        &mut self,
        modes: &[u8],
        picks: Option<Vec<(usize, u32)>>,
    ) -> Vec<GameEvent> {
        let mut events = Vec::new();
        let escaped = picks.is_none();
        let rows = picks.unwrap_or_default().into_iter();
        let mut picked = rows.filter_map(|(row, _)| modes.get(row).copied());
        let first = picked.next();
        let current = self.options.vanq_sortmode;
        let skip = |mode: &u8| *mode == current;
        let choice = first.filter(skip).and_then(|_| picked.next()).or(first);
        self.options.vanq_sortmode = choice.unwrap_or(current);
        // only the menu of the vanquished has the orders that count
        if modes.contains(&VANQ_COUNT_H_L) {
            self.list_vanquished(&mut events);
        } else if !escaped {
            events.extend(self.genocided_page(false, false));
        }
        events
    }

    /// `#vanquished`; the `m` prefix asks for the order first, whose escape
    /// still shows the page.
    // C: insight.c dovanquished
    pub(super) fn dovanquished(&mut self, menu: bool, events: &mut Vec<GameEvent>) {
        if menu {
            self.set_vanq_order(true);
        } else {
            self.list_vanquished(events);
        }
    }

    // C: insight.c list_vanquished
    fn list_vanquished(&self, events: &mut Vec<GameEvent>) {
        match self.vanquished_page(false) {
            Some(page) => events.push(page),
            None => say(events, Messages::none_vanquished(self.locale)),
        }
    }

    /// All the dead monsters, not just those the hero killed; none is no page.
    /// A dump has no blank lines around the list.
    // C: insight.c list_vanquished
    pub fn vanquished_page(&self, dumping: bool) -> Option<GameEvent> {
        let loc = self.locale;
        let mode = self.options.vanq_sortmode;
        let kinds = 0..self.ruleset.monsters.len();
        let mut kinds: Vec<Mndx> = kinds.filter(|m| self.died(*m) != 0).collect();
        kinds.sort_by(|a, b| self.vanqsort_cmp(mode, *a, *b));
        let headed = by_class(mode) && kinds.len() > 1;
        let mut lines = Vec::new();
        let blank = |lines: &mut Vec<String>| lines.extend((!dumping).then(String::new));
        blank(&mut lines);
        let mut head = None;
        let mut was_uniq = false;
        for &m in &kinds {
            let def = &self.ruleset.monsters[m];
            let class = (def.glyph, is_rider(def));
            if headed && head.replace(class) != Some(class) {
                lines.push(self.class_heading(def));
            }
            if uniq_critter(def) {
                was_uniq = true;
            } else if std::mem::take(&mut was_uniq) && mode == VANQ_ALPHA_SEP {
                lines.push(String::new());
            }
            let line = self.vanquished_line(m);
            let pfx = indent(&line) + usize::from(headed);
            lines.push(format!("{}{line}", " ".repeat(pfx)));
        }
        if kinds.len() > 1 {
            blank(&mut lines);
            let total = kinds.iter().map(|m| i64::from(self.died(*m))).sum();
            lines.push(Messages::vanquished_total(total, loc));
        }
        let title = Messages::vanquished_title(loc).to_string();
        (!kinds.is_empty()).then_some(GameEvent::Page { title, lines })
    }

    // C: part of insight.c list_vanquished, list_genocided
    fn class_heading(&self, def: &MonsterDef) -> String {
        if is_rider(def) {
            return Messages::rider_heading(self.locale).to_string();
        }
        let explain = class_of(def.glyph).1.map_or("", |c| c.explain);
        capitalize_first(&t_explain(explain, self.locale))
    }

    /// One species of the list, without the spaces before it.
    // C: part of insight.c list_vanquished
    fn vanquished_line(&self, m: Mndx) -> String {
        let (loc, nkilled) = (self.locale, i64::from(self.died(m)));
        let def = &self.ruleset.monsters[m];
        let name = t_monster(self.neutral_name(m), loc);
        let en = loc == Locale::En;
        if uniq_critter(def) {
            let the = if en && !type_is_pname(def) {
                "the "
            } else {
                ""
            };
            return match nkilled {
                1 => format!("{the}{name}"),
                n => format!("{the}{name} ({})", Messages::n_times(n, loc)),
            };
        }
        // trolls or undead might have come back, but we don't keep track
        match nkilled {
            1 if en => an(&name),
            1 => name,
            n if en => format!("{n:3} {}", makeplural(&name)),
            n => format!("{n:3} {}", counted_form(n.unsigned_abs(), &name)),
        }
    }

    /// The species that are gone; none is no page. `genoing` is from a
    /// question of genocide, which leaves the extinct ones out.
    // C: insight.c list_genocided
    pub fn genocided_page(&self, genoing: bool, dumping: bool) -> Option<GameEvent> {
        let loc = self.locale;
        let over = self.game_end().is_some();
        let both = !genoing && (over || self.wizard() || self.discover());
        let ngenocided = self.num_genocides();
        let nextinct = if both { self.num_extinct() } else { 0 };
        let mut gone = self.num_gone(G_GENOD | if both { G_EXTINCT } else { 0 });
        // the orders that count make no sense here
        let mode = match self.options.vanq_sortmode {
            VANQ_COUNT_H_L | VANQ_COUNT_L_H => VANQ_ALPHA_MIX,
            mode => mode,
        };
        gone.sort_by(|a, b| self.vanqsort_cmp(mode, *a, *b));
        let headed = by_class(mode) && gone.len() > 1;
        let mut lines = Vec::new();
        let blank = |lines: &mut Vec<String>| lines.extend((!dumping).then(String::new));
        blank(&mut lines);
        let mut head = None;
        for &m in &gone {
            let def = &self.ruleset.monsters[m];
            if headed && head.replace(def.glyph) != Some(def.glyph) {
                lines.push(self.class_heading(def));
            }
            let name = self.neutral_name(m);
            lines.push(Messages::genocided_row(name, !self.is_genod(m), loc));
        }
        blank(&mut lines);
        let totals = [(ngenocided, false), (nextinct, true)];
        let totals = totals.into_iter().filter(|(n, _)| *n > 0);
        lines.extend(totals.map(|(n, extinct)| Messages::genocided_total(n, extinct, loc)));
        let title = Messages::genocided_title(ngenocided > 0, nextinct > 0, loc);
        let title = title.to_string();
        (!gone.is_empty()).then_some(GameEvent::Page { title, lines })
    }

    /// `list_genocided(defquery, FALSE)`: `'g'` is from a question of
    /// genocide, `'a'` asks for the order when there is one.
    // C: insight.c list_genocided, dogenocided
    pub(crate) fn list_genocided(&mut self, defquery: char, events: &mut Vec<GameEvent>) {
        let genoing = defquery == 'g';
        match self.genocided_page(genoing, false) {
            None => say(events, Messages::none_genocided(genoing, self.locale)),
            Some(_) if defquery == 'a' && self.types_gone() > 1 => self.set_vanq_order(false),
            Some(page) => events.push(page),
        }
    }

    /// How many species the list of `#genocided` has.
    fn types_gone(&self) -> usize {
        let both = self.wizard() || self.discover();
        let extinct = if both { self.num_extinct() } else { 0 };
        self.num_genocides() + extinct
    }

    /// The species that died out, the unique ones aside.
    // C: insight.c num_extinct
    pub fn num_extinct(&self) -> usize {
        let gone = self.num_gone(G_EXTINCT);
        gone.iter().filter(|m| !self.is_genod(**m)).count()
    }

    /// The species with one of `mvflags`, in the order of `mons[]`, the unique
    /// ones aside, which are never reported.
    // C: insight.c num_gone
    fn num_gone(&self, mvflags: u8) -> Vec<Mndx> {
        let kinds = self.ruleset.monsters.iter().enumerate();
        let gone = kinds.filter(|(m, def)| !uniq_critter(def) && self.mv_has(*m, mvflags));
        gone.map(|(m, _)| m).collect()
    }
}
