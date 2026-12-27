//! The options kept for the next game, which the page stores, those it draws itself, and
//! the opening of a game.

use wasm_bindgen::prelude::*;

use nethacked_agent::KeptOptions;

use crate::WasmGameSession;

impl WasmGameSession {
    /// Gives the session the drawn options of `kept` and keeps what changes from now on.
    pub(crate) fn keep(&mut self, mut kept: KeptOptions) {
        self.session.set_drawn(kept.drawn());
        kept.watch(self.session.world());
        self.kept = kept;
    }

    fn opening_value(&self) -> serde_json::Value {
        let (legend, mut greeting) = self.session.opening();
        greeting.splice(0..0, self.refused.iter().cloned());
        serde_json::json!({ "legend": legend, "greeting": greeting })
    }
}

#[wasm_bindgen]
impl WasmGameSession {
    /// The kept options of a restored game, which keeps its own values.
    #[wasm_bindgen(js_name = keepOptions)]
    pub fn keep_options(&mut self, text: &str) {
        self.keep(KeptOptions::parse(text));
    }

    /// The text to store if the options changed since the last call.
    #[wasm_bindgen(js_name = changedOptions)]
    pub fn changed_options(&mut self) -> Option<String> {
        let changed = self.kept.note(self.session.world(), self.session.drawn());
        changed.then(|| self.kept.text())
    }

    /// Sets an option by name (`name`, `!name`, `name:value`); the lines said, as JSON.
    #[wasm_bindgen(js_name = setOption)]
    pub fn set_option(&mut self, statement: &str) -> String {
        let said = self.session.set_option(statement).messages;
        serde_json::to_string(&said).unwrap_or_default()
    }

    /// Whether the option the page or the terminal draws is on.
    pub fn draws(&self, name: &str) -> bool {
        self.session.draws(name)
    }

    /// Whether Space waits (C `rest_on_space`); else it is no command.
    #[wasm_bindgen(js_name = restsOnSpace)]
    pub fn rests_on_space(&self) -> bool {
        self.session.world().options.rest_on_space
    }

    /// `{"legend": [..], "greeting": [..]}` of a new game; both are empty while she may
    /// still be made again.
    // C: allmain.c newgame
    #[wasm_bindgen(js_name = openingJson)]
    pub fn opening_json(&self) -> String {
        self.opening_value().to_string()
    }
}

#[cfg(test)]
mod tests {
    use crate::choice::WasmChoice;

    #[test]
    fn a_game_takes_the_kept_options_and_gives_back_what_changes() {
        let mut choice = WasmChoice::new(3, "Ann", "none", "uk", "").unwrap();
        choice.set_options("legacy\n!hilite_pet\nzzz\n");
        choice.key("y");
        choice.key("a");
        let mut s = choice.into_session().unwrap();
        assert!(!s.draws("hilite_pet") && s.draws("time"));
        let opening = s.opening_value();
        assert!(!opening["legend"].as_array().unwrap().is_empty());
        assert_eq!(opening["greeting"][0], "Невідома опція 'zzz'.");
        assert_eq!(s.changed_options(), None);
        s.set_option("autopickup");
        let text = s.changed_options().unwrap();
        assert_eq!(text, "legacy\n!hilite_pet\nzzz\nautopickup\n");
    }
}
