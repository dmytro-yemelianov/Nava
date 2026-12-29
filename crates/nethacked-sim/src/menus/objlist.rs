//! The menu of objects (C `pickup.c query_objlist`).

use nethacked_arena::ItemId;
use nethacked_i18n::Messages;
use nethacked_types::ItemClass;

use super::{MenuLine, MenuObj};
use crate::world::SimulationWorld;

/// How an object menu lists and picks (C's `qflags` of `query_objlist`).
#[derive(Debug, Clone, Copy, Default)]
pub struct ObjlistFlags {
    /// `AUTOSELECT_SINGLE`: one object is picked without asking.
    pub autoselect_single: bool,
    /// `USE_INVLET`: the rows have the letters of the pack, and go by them.
    pub use_invlet: bool,
    /// No `INVORDER_SORT`: one list without headings, which `,` has without `sortpack`.
    pub flat: bool,
    /// `INCLUDE_VENOM`.
    pub venom: bool,
    /// `FEEL_COCKATRICE`.
    pub feel_cockatrice: bool,
    /// C `gt.this_title`: a line above the first heading.
    pub this_title: Option<&'static str>,
}

impl SimulationWorld {
    /// The lines of the objects `allowed`, under the headings of their classes unless `flat`, by
    /// letter or as `sortloot` has them.
    // C: part of pickup.c query_objlist
    pub fn objlist_lines(
        &mut self,
        allowed: &[MenuObj],
        flags: ObjlistFlags,
    ) -> Vec<MenuLine<MenuObj>> {
        let by = self.menu_sort(flags.use_invlet);
        // the gold of the pack has the first letter
        let mut sorted: Vec<MenuObj> = allowed.to_vec();
        sorted.retain(|obj| *obj == MenuObj::Purse);
        let items: Vec<ItemId> = allowed.iter().filter_map(|obj| obj.item()).collect();
        sorted.extend(self.sortloot(&items, by).into_iter().map(MenuObj::Item));
        let title = flags.this_title.map(MenuLine::note);
        let mut rows: Vec<MenuLine<MenuObj>> = title.into_iter().collect();
        let listed = items.first().map_or(Vec::new(), |id| self.nobj_chain(*id));
        self.telling_sexes(&listed, |w| w.list_objects(&sorted, flags, &mut rows));
        rows
    }

    /// The rows of the objects of `sorted`, by class or `flat`.
    // C: part of pickup.c query_objlist
    fn list_objects(
        &mut self,
        sorted: &[MenuObj],
        flags: ObjlistFlags,
        rows: &mut Vec<MenuLine<MenuObj>>,
    ) {
        let venom = flags.venom.then_some(ItemClass::Venom);
        if flags.flat {
            return self.push_objects(sorted, flags, true, rows);
        }
        let mut first = true;
        for c in self.inv_order().into_iter().chain(venom) {
            let mut of_class = sorted.to_vec();
            of_class.retain(|obj| obj.class(self) == c);
            if of_class.is_empty() {
                continue;
            }
            rows.push(MenuLine {
                heading: true,
                ..MenuLine::note(Messages::let_to_name(Some(c), false, self.locale))
            });
            self.push_objects(&of_class, flags, first, rows);
            first = false;
        }
    }

    /// A row for each of `objs`; gold that is the first row of all has the letter `$`.
    // C: part of pickup.c query_objlist
    fn push_objects(
        &mut self,
        objs: &[MenuObj],
        flags: ObjlistFlags,
        mut first: bool,
        rows: &mut Vec<MenuLine<MenuObj>>,
    ) {
        for &obj in objs {
            let c = obj.class(self);
            let text = obj.priced_name(self); // with doname's " (unpaid, ..)"
            let (keys, auto) = match flags.use_invlet {
                true => (keys(obj.letter(self), c), false),
                false if first && c == ItemClass::Coin => (keys('$', c), false),
                false => (c.symbol().to_string(), true),
            };
            first = false;
            let id = match obj {
                MenuObj::Purse => None,
                MenuObj::Item(id) => Some(id),
            };
            rows.push(MenuLine {
                auto,
                symbol: self.menu_glyph(id),
                ..MenuLine::choice(obj, text, keys)
            });
        }
    }
}

/// The letter of a row, then the symbol of its class unless they are the same.
fn keys(letter: char, class: ItemClass) -> String {
    let symbol = Some(class.symbol()).filter(|symbol| *symbol != letter);
    [Some(letter), symbol].into_iter().flatten().collect()
}
