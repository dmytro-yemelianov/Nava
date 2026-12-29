//! The cursor of a position prompt for the page: where it starts, the keys that step to the
//! things of the map, and the squares the map marks. And the page's wish for less motion.

use nethacked_agent::{goodpos_cell, Answer, GetposCursor, MarkStyle};
use nethacked_sim::Coord;
use wasm_bindgen::prelude::*;

use crate::WasmGameSession;

#[wasm_bindgen]
impl WasmGameSession {
    /// Opens the cursor of the position prompt `prompt_id`, `text`: where it starts, as
    /// `{x, y}` JSON.
    #[wasm_bindgen(js_name = cursorStartJson)]
    pub fn cursor_start_json(&mut self, prompt_id: &str, text: &str) -> String {
        self.cursor = GetposCursor::open(&mut self.session, prompt_id, text);
        serde_json::to_string(&self.cursor.at()).unwrap_or_default()
    }

    /// One key of the cursor at `x`, `y`, `typed` unless an arrow, a facing or a button
    /// gave it: `{at, top, page, menu, end}` JSON, what the page draws after it ([`nethacked_agent::CursorStep`]). `null` for a key that C has not.
    #[wasm_bindgen(js_name = cursorKeyJson)]
    pub fn cursor_key_json(&mut self, key: &str, x: usize, y: usize, typed: bool) -> String {
        let mut chars = key.chars();
        let key = match (key, chars.next(), chars.next()) {
            ("Escape", ..) => Some('\x1b'),
            ("Enter", ..) => Some('\r'),
            (_, Some(c), None) => Some(c),
            _ => None,
        };
        // a mouse or a look in the scene may have moved it
        self.cursor.point(Coord::new_unchecked(x, y));
        let step = key.map(|key| self.cursor.press(&mut self.session, key, typed));
        serde_json::to_string(&step).unwrap_or_default()
    }

    /// The answer to the menu of [`Self::cursor_key_json`], an `Answer` as JSON; the same
    /// JSON comes back.
    #[wasm_bindgen(js_name = cursorMenuJson)]
    pub fn cursor_menu_json(&mut self, answer: &str) -> String {
        let answer = serde_json::from_str(answer).unwrap_or(Answer::Cancel);
        let step = self.cursor.menu_picked(&mut self.session, &answer);
        serde_json::to_string(&step).unwrap_or_default()
    }

    /// The squares to mark: `{"symbol": cell or null, "squares": [{x, y}]}`. With a symbol
    /// it is drawn over each square, else each square has the mark's background.
    #[wasm_bindgen(js_name = cursorMarksJson)]
    pub fn cursor_marks_json(&self) -> String {
        let (style, squares) = self.cursor.marks();
        let symbol = (style == MarkStyle::Symbol).then(goodpos_cell);
        serde_json::json!({ "symbol": symbol, "squares": squares }).to_string()
    }

    /// The page asks for less motion: no effect is drawn over the map or in the scene.
    #[wasm_bindgen(js_name = setLessMotion)]
    pub fn set_less_motion(&mut self, less: bool) {
        self.session.set_less_motion(less);
    }
}
