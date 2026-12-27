//! The menu of objects (C `pickup.c query_objlist`).

use nethacked_arena::ItemId;
use nethacked_data::object_tables::DEF_INV_ORDER;
use nethacked_i18n::Messages;
use nethacked_types::ItemClass;

use super::{MenuLine, MenuObj};
use crate::invent::SortLoot;
use crate::world::SimulationWorld;

/// How an object menu lists and picks (C's `qflags` of `query_objlist`, with
/// `INVORDER_SORT`, which every caller passes).
#[derive(Debug, Clone, Copy, Default)]
pub struct ObjlistFlags {
    /// `AUTOSELECT_SINGLE`: one object is picked without asking.
    pub autoselect_single: bool,
    /// `USE_INVLET`: the rows have the letters of the pack, and go by them.
    pub use_invlet: bool,
    /// `INCLUDE_VENOM`.
    pub venom: bool,
    /// `FEEL_COCKATRICE`.
    pub feel_cockatrice: bool,
    /// C `gt.this_title`: a line above the first heading.
    pub this_title: Option<&'static str>,
}

impl SimulationWorld {
    /// The lines of the objects `allowed`, under the headings of their classes, by letter or as
    /// `sortloot` has them.
    // C: part of pickup.c query_objlist
    pub fn objlist_lines(
        &mut self,
        allowed: &[MenuObj],
        flags: ObjlistFlags,
    ) -> Vec<MenuLine<MenuObj>> {
        let by = match flags.use_invlet {
            true => SortLoot::Invlet,
            false => SortLoot::Loot,
        };
        // the gold of the pack has the first letter
        let mut sorted: Vec<MenuObj> = allowed.to_vec();
        sorted.retain(|obj| *obj == MenuObj::Purse);
        let items: Vec<ItemId> = allowed.iter().filter_map(|obj| obj.item()).collect();
        sorted.extend(self.sortloot(&items, by).into_iter().map(MenuObj::Item));
        let title = flags.this_title.map(MenuLine::note);
        let mut rows: Vec<MenuLine<MenuObj>> = title.into_iter().collect();
        let venom = flags.venom.then_some(ItemClass::Venom);
        let mut first = true;
        for c in DEF_INV_ORDER.iter().copied().chain(venom) {
            let mut of_class = sorted.clone();
            of_class.retain(|obj| obj.class(self) == c);
            if of_class.is_empty() {
                continue;
            }
            rows.push(MenuLine {
                heading: true,
                ..MenuLine::note(Messages::let_to_name(Some(c), false, self.locale))
            });
            for obj in of_class {
                let text = obj.priced_name(self); // with doname's " (unpaid, ..)"
                let (keys, auto) = match flags.use_invlet {
                    true => (keys(obj.letter(self), c), false),
                    false if first && c == ItemClass::Coin => (keys('$', c), false),
                    false => (c.symbol().to_string(), true),
                };
                first = false;
                rows.push(MenuLine {
                    auto,
                    ..MenuLine::choice(obj, text, keys)
                });
            }
        }
        rows
    }
}

/// The letter of a row, then the symbol of its class unless they are the same.
fn keys(letter: char, class: ItemClass) -> String {
    let symbol = Some(class.symbol()).filter(|symbol| *symbol != letter);
    [Some(letter), symbol].into_iter().flatten().collect()
}
