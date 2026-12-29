//! The inventory list (C `invent.c`): the whole pack or the objects with given
//! letters, by class (`display_pickinv`), and the letters in use that
//! `#adjust` shows (`display_used_invlets`). The purse has the row of C's `$`
//! stack in both. The in-use list is the agent's.

use nethacked_arena::ItemId;
use nethacked_data::{ItemKindId as K, NO_COLOR};
use nethacked_i18n::{InUse, Messages};
use nethacked_types::ItemClass;

use super::letters::{GOLD_SYM, NOINVSYM};
use super::sortloot::SortLoot;
use crate::objnam::PuzzlingLetters;
use crate::world::SimulationWorld;

/// C `HANDS_SYM`.
const HANDS_SYM: char = '-';

/// What C shows for a list of carried objects.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InvView {
    /// Nothing is carried: a message.
    Empty(String),
    /// One candidate: its line, a message and not a menu.
    Line(String),
    /// A menu; empty when no object has any of the letters.
    Menu(Vec<InvRow>),
}

/// A row of an inventory menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InvRow {
    /// The heading of a class.
    Heading(String),
    Item {
        /// The object; `None` for the purse (`$`) and for the extra choice
        /// ("your bare hands").
        id: Option<ItemId>,
        /// The letter that selects it. Several objects may have `#`.
        letter: char,
        /// `doname`.
        text: String,
        /// The C colour index of its glyph.
        color: u8,
    },
}

/// What a list shows beside the objects it is given.
#[derive(Debug, Clone, Copy)]
struct Shown {
    /// The hero's gold, if she has any.
    purse: bool,
    /// The hero saw all of them before their glyphs were taken.
    observed: bool,
    /// The corpses whose sex is told.
    puzzling: Option<PuzzlingLetters>,
}

/// The place of a letter in a list: gold, `a`-`z`, `A`-`Z`, `#`.
// C: invent.c invletter_value
pub fn invletter_value(letter: char) -> u32 {
    let from = |first: char, value: u32| letter as u32 - first as u32 + value;
    match letter {
        GOLD_SYM => 1,
        'a'..='z' => from('a', 2),
        'A'..='Z' => from('A', 28),
        NOINVSYM => 54,
        _ => 55,
    }
}

impl SimulationWorld {
    /// The objects of the pack with the letters `lets`, or all of them
    /// (`None` or no letter), after `xtra_choice`, which is no object ("your
    /// bare hands"). One letter gives the object's line; the whole pack is a
    /// menu even with one object in it. The names are what the hero sees once
    /// she looks; [`Self::display_pickinv_observe`] also stores that she did.
    ///
    /// Not modelled: the permanent inventory window, the wizard's `^I` list,
    /// the options `force_invmenu` (its "(list everything)" row) and
    /// `menu_head_objsym`, the in-use list (the
    /// agent's `see_worn`), and a hallucinated glyph (the display RNG).
    // decided: C has the wizard's `^I` list, its `identify` and `identify_pack`: a tool of C's
    // developers
    // C: invent.c display_pickinv
    pub fn display_pickinv(&self, lets: Option<&str>, xtra_choice: Option<&str>) -> InvView {
        let lets = lets.filter(|lets| !lets.is_empty());
        let listed = lets.map_or(self.listed(), |lets| lets.chars().count());
        match (listed, xtra_choice) {
            (0, None) => InvView::Empty(Messages::not_carrying_anything(self.locale).into()),
            (0, Some(txt)) => InvView::Line(format!("{HANDS_SYM} - {txt}.")),
            (1, None) if lets.is_some() => {
                let gold = (lets == Some("$") && self.player_gold > 0)
                    .then(|| (GOLD_SYM, self.gold_view(self.player_gold)));
                let item = |otmp| (self.inv_letter(otmp), self.obj_view(otmp));
                match gold.or(self.lettered(lets).map(item)) {
                    Some((letter, obj)) => {
                        InvView::Line(Messages::in_use_line(letter, &obj, true, self.locale))
                    }
                    None => InvView::Menu(Vec::new()),
                }
            }
            _ => InvView::Menu(self.pickinv_menu(lets, xtra_choice)),
        }
    }

    /// The menu of [`Self::display_pickinv`]: by class, venom last, and by
    /// letter inside a class.
    // C: invent.c display_pickinv
    fn pickinv_menu(&self, lets: Option<&str>, xtra_choice: Option<&str>) -> Vec<InvRow> {
        let mut rows = Vec::new();
        if let Some(txt) = xtra_choice {
            if self.options.sortpack {
                let heading = Messages::in_use_heading(InUse::Miscellaneous, self.locale);
                rows.push(InvRow::Heading(heading.into()));
            }
            rows.push(InvRow::Item {
                id: None,
                letter: HANDS_SYM,
                text: txt.into(),
                color: NO_COLOR,
            });
        }
        let mut invent = self.invent();
        invent.retain(|otmp| lets.is_none_or(|lets| lets.contains(self.inv_letter(*otmp))));
        let invent = self.loot_order(&invent, self.pickinv_sort());
        let shown = Shown {
            purse: lets.is_none_or(|lets| lets.contains(GOLD_SYM)),
            // sortloot classifies, and so observes, a pack of two or more
            observed: self.listed() > 1 && self.observes(),
            puzzling: self.puzzling_pack(),
        };
        self.rows_by_class(&invent, shown, Some(ItemClass::Venom), &mut rows);
        rows
    }

    /// The order of the pack's list: by letter, or as loot with the option
    /// `sortloot:full`.
    // C: part of `display_pickinv` (invent.c)
    fn pickinv_sort(&self) -> SortLoot {
        match self.options.sortloot {
            'f' => SortLoot::Loot,
            _ => SortLoot::Invlet,
        }
    }

    /// [`Self::display_pickinv`] with what C does to the objects: sorting a
    /// pack of two or more observes each of them, and so does naming one.
    // C: invent.c display_pickinv
    pub fn display_pickinv_observe(
        &mut self,
        lets: Option<&str>,
        xtra_choice: Option<&str>,
    ) -> InvView {
        self.reassign_loose();
        let mut view = self.display_pickinv(lets, xtra_choice);
        match &mut view {
            InvView::Empty(_) => {}
            InvView::Line(_) => match self.lettered(lets) {
                Some(otmp) => self.observe_for_name(otmp),
                None if lets.is_some_and(|lets| lets.starts_with(GOLD_SYM)) => {
                    self.observe_purse();
                }
                None => {}
            },
            InvView::Menu(rows) => {
                if self.listed() > 1 {
                    let pack = self.invent();
                    let _ = self.sortloot(&pack, self.pickinv_sort());
                    self.observe_purse(); // one of the list C sorts, whatever `lets` shows
                }
                self.observe_rows(rows);
                self.price_rows(rows);
            }
        }
        view
    }

    /// The rows' `doname` again for each object whose price it prints, with
    /// C's `currency()` (objnam.c:1658): a hallucinating hero's draw.
    // C: objnam.c doname
    fn price_rows(&mut self, rows: &mut [InvRow]) {
        if !self.hallucination() {
            return;
        }
        let named = rows.iter_mut().filter_map(|row| match row {
            InvRow::Item { id, text, .. } => Some(((*id)?, text)),
            InvRow::Heading(_) => None,
        });
        self.telling_sexes(&self.invent(), |w| {
            for (id, text) in named {
                *text = w.doname_drawn(id);
            }
        });
    }

    /// `i`: the objects with the letters `lets`, or the whole pack. Not
    /// modelled: a key C queued as the answer (`cmdq_pop`).
    // C: invent.c display_inventory
    pub fn display_inventory(&mut self, lets: Option<&str>) -> InvView {
        self.display_pickinv_observe(lets, None)
    }

    /// What `?` lists at `#adjust`'s "to what" prompt, under
    /// `Messages::inventory_letters_used`: the pack by class, without the
    /// object `avoid` (the stack being split). It goes by the order of the
    /// pack, where `#` comes first, and has no venom.
    // C: invent.c display_used_invlets
    pub fn display_used_invlets(&self, avoid: Option<char>) -> Vec<InvRow> {
        let mut invent = self.invent();
        invent.retain(|otmp| Some(self.inv_letter(*otmp)) != avoid);
        let mut rows = Vec::new();
        let shown = Shown {
            purse: avoid != Some(GOLD_SYM),
            observed: false,
            puzzling: None,
        };
        self.rows_by_class(&invent, shown, None, &mut rows);
        rows
    }

    /// Stores that the hero looked at the objects of `rows`, as `doname` does
    /// for each row C adds to a menu.
    pub fn observe_rows(&mut self, rows: &[InvRow]) {
        for row in rows {
            match row {
                InvRow::Item { id: Some(id), .. } => {
                    self.observe_for_name(*id);
                    self.record_shown_price(*id, false);
                    self.look_at_tin(*id);
                }
                InvRow::Item { letter, .. } if *letter == GOLD_SYM => self.observe_purse(),
                _ => {}
            }
        }
    }

    /// The name of a tin whose making is not settled (an empty one) draws one.
    // C: objnam.c xname_flags; eat.c tin_details
    pub(crate) fn look_at_tin(&mut self, id: ItemId) {
        if self.otyp(id) == Some(K::TIN) && self.arena.items[id].obj.known {
            self.tin_variety(id, true);
        }
    }

    /// The first object of the pack with the first of the letters `lets`.
    fn lettered(&self, lets: Option<&str>) -> Option<ItemId> {
        let letter = lets?.chars().next()?;
        let mut invent = self.invent().into_iter();
        invent.find(|otmp| self.inv_letter(*otmp) == letter)
    }

    /// How many objects C's pack has: the purse is one while there is gold.
    fn listed(&self) -> usize {
        self.invent().len() + usize::from(self.player_gold > 0)
    }

    /// The symbol and colour a menu shows for the object `id`, `None` for the gold.
    // C: invent.c display_pickinv, pickup.c query_objlist (obj_to_glyph)
    pub fn menu_glyph(&self, id: Option<ItemId>) -> Option<(char, u8)> {
        let Some(id) = id else {
            return Some((GOLD_SYM, self.oc_color(K::GOLD_PIECE)));
        };
        let item = self.arena.items.get(id)?;
        Some(self.obj_to_glyph(item, item.obj.dknown))
    }

    /// The purse as C's `$` stack; none while it is empty.
    fn purse_row(&self) -> Option<InvRow> {
        let row = |text| InvRow::Item {
            id: None,
            letter: GOLD_SYM,
            text,
            color: self.oc_color(K::GOLD_PIECE),
        };
        self.purse_name().map(row)
    }

    /// Adds a heading and the objects of `ids`, in their order, for each class
    /// that has any, `last` after those of the pack's order; without the
    /// option `sortpack` all of them in one list.
    fn rows_by_class(
        &self,
        ids: &[ItemId],
        shown: Shown,
        last: Option<ItemClass>,
        rows: &mut Vec<InvRow>,
    ) {
        if !self.options.sortpack {
            rows.extend(shown.purse.then(|| self.purse_row()).flatten());
            rows.extend(ids.iter().map(|&id| self.item_row(id, shown)));
            return;
        }
        for class in self.inv_order().into_iter().chain(last) {
            let of_class = |id: &&ItemId| self.arena.items[**id].class == class;
            let mut of_class = ids.iter().filter(of_class).peekable();
            let gold = shown.purse && class == ItemClass::Coin;
            let gold = gold.then(|| self.purse_row()).flatten();
            if gold.is_some() || of_class.peek().is_some() {
                let heading = Messages::let_to_name(Some(class), false, self.locale);
                rows.push(InvRow::Heading(heading));
            }
            rows.extend(gold);
            rows.extend(of_class.map(|&id| self.item_row(id, shown)));
        }
    }

    /// The row of a carried object. C takes its glyph before `doname` observes
    /// it.
    fn item_row(&self, id: ItemId, shown: Shown) -> InvRow {
        let item = &self.arena.items[id];
        let dknown = shown.observed || item.obj.dknown;
        InvRow::Item {
            id: Some(id),
            letter: self.inv_letter(id),
            text: self.doname_with_cgender(id, shown.puzzling.as_ref()),
            color: self.obj_to_glyph(item, dknown).1,
        }
    }
}
