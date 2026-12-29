//! The options kept for the next game, which the page stores, those it draws itself, and
//! the opening of a game.

use wasm_bindgen::prelude::*;

use nethacked_agent::KeptOptions;
use nethacked_sim::options::PlayMode;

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
    /// The kept options of a restored game, which keeps its own values, before
    /// [`Self::start_clock_json`]: a `playmode` of the explore mode, or `explore` of the
    /// start screen (C `-X`), is asked about there.
    #[wasm_bindgen(js_name = keepOptions)]
    pub fn keep_options(&mut self, text: &str, explore: bool) {
        let kept = KeptOptions::parse(text);
        let (start, _) = kept.new_game(self.session.world().locale);
        let mode = if explore {
            PlayMode::Explore
        } else {
            start.options.playmode
        };
        self.session.restored_under(mode);
        self.keep(kept);
    }

    /// The question about the save file of a restored game; `undefined` for a normal game,
    /// whose file is deleted at once.
    #[wasm_bindgen(js_name = keepSaveQuestion)]
    pub fn keep_save_question(&self) -> Option<String> {
        self.session.keep_save_question()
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

    /// The rows of the menu `query_menu` asks a yes-or-no `prompt` in, as
    /// JSON; "null" when the question is a line.
    #[wasm_bindgen(js_name = ynMenuJson)]
    pub fn yn_menu_json(&self, prompt: &str) -> String {
        let prompt = serde_json::from_str(prompt).ok();
        let rows = prompt.and_then(|p| self.session.yn_menu(&p));
        serde_json::to_string(&rows).unwrap_or_default()
    }

    /// Whether the option the page or the terminal draws is on.
    pub fn draws(&self, name: &str) -> bool {
        self.session.draws(name)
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

    // GR38-8. C: allmain.c moveloop_preamble (`iflags.deferred_X`)
    #[test]
    fn a_restored_game_is_asked_about_the_kept_explore_mode() {
        use nethacked_agent::AgentSession;
        let mut new = AgentSession::new(3).unwrap();
        new.start_clock(0);
        let (restored, _) = AgentSession::restore(&new.save_bytes()).unwrap();
        let mut s = crate::WasmGameSession::from(restored);
        s.keep_options("playmode:explore\n", false);
        s.start_clock_json(0.0);
        assert!(s.session.pending_question().is_some());
    }
}
