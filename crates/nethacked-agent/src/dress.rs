//! What the options of `O` add to a menu or a list of objects on its way out:
//! the colours of `menucolors` and the symbols of `menu_objsyms`.

use nethacked_i18n::Messages;
use nethacked_sim::SimulationWorld;
use nethacked_types::ItemClass;

use crate::command::{ItemChoice, MenuItem, MenuMode, PromptKind, Reply};
use crate::getobj::carried_ids;

/// The classes that head a list, in the order C numbers them.
const CLASSES: [ItemClass; 15] = [
    ItemClass::Illegal,
    ItemClass::Weapon,
    ItemClass::Armor,
    ItemClass::Ring,
    ItemClass::Amulet,
    ItemClass::Tool,
    ItemClass::Food,
    ItemClass::Potion,
    ItemClass::Scroll,
    ItemClass::Spellbook,
    ItemClass::Wand,
    ItemClass::Coin,
    ItemClass::Gem,
    ItemClass::Rock,
    ItemClass::Ball,
];

/// Gives the menu or list a reply asks with its colours and symbols.
// C: windows.c add_menu, win/tty/wintty.c process_menu_window
pub(crate) fn dress(w: &SimulationWorld, reply: &mut Reply) {
    let Reply::Ask(prompt) = reply else {
        return;
    };
    match &mut prompt.kind {
        PromptKind::Menu { items, mode } => menu(w, items, *mode != MenuMode::None),
        PromptKind::Item {
            candidates, all, ..
        } => {
            list(w, candidates);
            list(w, all);
        }
        _ => {}
    }
}

fn menu(w: &SimulationWorld, items: &mut [MenuItem], picks: bool) {
    let screen = &w.options.screen;
    // a line that picks nothing is a head to the window (C `identifier == 0`)
    let has_heads = items.iter().any(|item| item.keys.is_empty());
    let symbols = screen.entry_symbols(has_heads);
    for item in items {
        if !symbols || item.keys.is_empty() {
            item.symbol = None;
        }
        if !item.heading {
            item.style = w.options.menu_coloring(&item.text);
        }
        if picks && screen.head_symbols() {
            head_symbol(w, &mut item.text);
        }
    }
}

/// A line that names a class gets the class's symbol after it, at column 8 or
/// after one blank.
// C: invent.c let_to_name (showsym)
fn head_symbol(w: &SimulationWorld, text: &mut String) {
    let named = |c: &ItemClass| Messages::let_to_name(Some(*c), false, w.locale) == *text;
    let Some(class) = CLASSES.into_iter().find(named) else {
        return;
    };
    let pad = 7usize.saturating_sub(text.chars().count());
    text.extend(std::iter::repeat_n(' ', pad));
    text.push_str(&format!("  ('{}')", w.class_symbol(class)));
}

/// The rows `?` and `*` list: they stand under heads with `sortpack`.
fn list(w: &SimulationWorld, rows: &mut [ItemChoice]) {
    let symbols = w.options.screen.entry_symbols(w.options.sortpack);
    let pack = carried_ids(w);
    for row in rows {
        row.style = w.options.menu_coloring(&row.name);
        let id = row.index.and_then(|i| pack.get(i).copied());
        let known = id.is_some() || row.letter == '$';
        row.symbol = (symbols && known).then(|| w.menu_glyph(id)).flatten();
    }
}
