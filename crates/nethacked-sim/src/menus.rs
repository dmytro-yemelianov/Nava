//! The object menus of C's `pickup.c`: what `query_category` and `query_objlist` list, and
//! what their picks let through. Who asks shows the lines, and reads the picks.

mod category;
mod obj;
mod objlist;

pub use category::{CategoryFlags, CategoryMenu, Filter, Pick};
pub use obj::MenuObj;
pub use objlist::ObjlistFlags;

use crate::question::{AskForm, QuestionRow, Then};
use crate::world::SimulationWorld;

/// A line of a menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuLine<T> {
    /// What it picks; `None` for a line that is no choice.
    pub pick: Option<T>,
    pub text: String,
    /// The keys that pick it; the first is shown.
    pub keys: String,
    /// C `add_menu_heading`.
    pub heading: bool,
    /// The window gives it a letter, before its `keys`.
    pub auto: bool,
    /// The symbol and colour of the object the line stands for (C `add_menu`'s glyph).
    pub symbol: Option<(char, u8)>,
}

impl<T> MenuLine<T> {
    fn choice(pick: T, text: impl Into<String>, keys: impl Into<String>) -> Self {
        Self {
            pick: Some(pick),
            text: text.into(),
            keys: keys.into(),
            heading: false,
            auto: false,
            symbol: None,
        }
    }

    /// C `add_menu_str`.
    fn note(text: impl Into<String>) -> Self {
        Self {
            pick: None,
            text: text.into(),
            keys: String::new(),
            heading: false,
            auto: false,
            symbol: None,
        }
    }
}

impl SimulationWorld {
    /// Asks a menu of `lines` under `title`; `then` is given what each row picks.
    // C: windows.c select_menu
    pub(crate) fn ask_menu<T>(
        &mut self,
        title: &str,
        lines: Vec<MenuLine<T>>,
        then: impl FnOnce(Vec<T>) -> Then,
        item: impl Fn(&T) -> nethacked_arena::ItemId,
    ) {
        let (mut rows, mut heads, mut picks) = (Vec::new(), Vec::new(), Vec::new());
        for line in lines {
            let Some(pick) = line.pick else {
                heads.push((rows.len(), line.text));
                continue;
            };
            rows.push(QuestionRow {
                item: item(&pick),
                letter: line.keys.chars().next().unwrap_or(' '),
                text: line.text,
            });
            picks.push(pick);
        }
        self.ask(title.into(), AskForm::Menu { rows, heads }, then(picks));
    }
}
