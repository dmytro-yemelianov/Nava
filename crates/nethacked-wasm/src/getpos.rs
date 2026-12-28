//! The cursor of a position prompt for the page: where it starts, the keys that step to the
//! things of the map, and the squares the map marks. And the page's wish for less motion.

use nethacked_agent::{goodpos_cell, GetposCursor, MarkStyle};
use nethacked_sim::Coord;
use wasm_bindgen::prelude::*;

use crate::WasmGameSession;

#[wasm_bindgen]
impl WasmGameSession {
    /// Opens the cursor of a position prompt: where it starts, as `{x, y}` JSON.
    #[wasm_bindgen(js_name = cursorStartJson)]
    pub fn cursor_start_json(&mut self, prompt_id: &str) -> String {
        self.cursor = GetposCursor::open(&mut self.session);
        serde_json::to_string(&self.session.cursor_start(prompt_id)).unwrap_or_default()
    }

    /// One key of the cursor at `x`, `y`: `{x, y}` JSON of where it is after a key that
    /// steps to a thing of the map or changes the marks, `null` for any other key.
    #[wasm_bindgen(js_name = cursorKeyJson)]
    pub fn cursor_key_json(&mut self, key: &str, x: usize, y: usize) -> String {
        let mut at = Coord::new_unchecked(x, y);
        let mut chars = key.chars();
        let handled = match (chars.next(), chars.next()) {
            (Some(c), None) => self.cursor.key(&mut self.session, c, &mut at),
            _ => false,
        };
        serde_json::to_string(&handled.then_some(at)).unwrap_or_default()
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
