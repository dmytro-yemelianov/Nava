//! Save, restore and the engine's fixed UI lines for the browser. The page
//! keeps the bytes (one per name in `localStorage`); the engine owns the text.

use std::sync::Arc;

use nethacked_agent::{save::ruleset_of_save, AgentSession};
use nethacked_data::ruleset::{Ruleset, RulesetRef};
use wasm_bindgen::prelude::*;

use crate::{WasmGameSession, WasmPack};

/// A restored game and C's greeting lines; `take` hands out the session once.
#[wasm_bindgen]
pub struct WasmRestore {
    session: Option<AgentSession>,
    greeting: Vec<String>,
}

#[wasm_bindgen]
impl WasmRestore {
    /// The greeting lines as a JSON array of strings.
    #[wasm_bindgen(js_name = greetingJson)]
    pub fn greeting_json(&self) -> String {
        serde_json::to_string(&self.greeting).unwrap_or_default()
    }

    /// The restored session (once; an error after that).
    pub fn take(&mut self) -> Result<WasmGameSession, JsValue> {
        self.take_session().map_err(|e| JsValue::from_str(&e))
    }
}

impl WasmRestore {
    fn take_session(&mut self) -> Result<WasmGameSession, String> {
        let session = self.session.take().ok_or("already taken")?;
        Ok(session.into())
    }
}

fn restore_inner(bytes: &[u8], rs: Arc<Ruleset>, rref: &RulesetRef) -> Result<WasmRestore, String> {
    let (session, greeting) = AgentSession::restore_with_ruleset(bytes, rs, rref)?;
    Ok(WasmRestore {
        session: Some(session),
        greeting,
    })
}

/// C `dorecover` on saved bytes (vanilla rules). The error is the engine's
/// localized message.
#[wasm_bindgen(js_name = restoreSave)]
pub fn restore_save(bytes: &[u8]) -> Result<WasmRestore, JsValue> {
    restore_inner(bytes, Ruleset::vanilla(), &RulesetRef::vanilla())
        .map_err(|e| JsValue::from_str(&e))
}

/// `restoreSave` under the rules of `pack`.
#[wasm_bindgen(js_name = restoreSaveWithPack)]
pub fn restore_save_with_pack(bytes: &[u8], pack: &WasmPack) -> Result<WasmRestore, JsValue> {
    let (rs, rref) = pack.ruleset_and_ref();
    restore_inner(bytes, rs, &rref).map_err(|e| JsValue::from_str(&e))
}

/// The `{"id", "version", "hash"}` of the rules a save names, else `null`: the page looks
/// for that pack.
#[wasm_bindgen(js_name = saveRulesetJson)]
pub fn save_ruleset_json(bytes: &[u8]) -> String {
    serde_json::to_string(&ruleset_of_save(bytes)).unwrap_or_default()
}

#[wasm_bindgen]
impl WasmGameSession {
    /// The save of this session (C `dosave0`), without ending it.
    #[wasm_bindgen(js_name = saveBytes)]
    pub fn save_bytes(&self) -> Vec<u8> {
        self.session.save_bytes()
    }

    /// C's new-game greeting as a JSON array of lines.
    #[wasm_bindgen(js_name = welcomeJson)]
    pub fn welcome_json(&self) -> String {
        serde_json::to_string(&self.session.welcome()).unwrap_or_default()
    }

    /// C's two lines around a save, in order: "Saving..." then "Be seeing you...".
    #[wasm_bindgen(js_name = saveLinesJson)]
    pub fn save_lines_json(&self) -> String {
        serde_json::to_string(&self.session.save_lines()).unwrap_or_default()
    }

    /// tty `--More--`, localized.
    #[wasm_bindgen(js_name = moreLabel)]
    pub fn more_label(&self) -> String {
        self.session.more_label()
    }

    /// `{"window": [..], "line": ".."}` at the first cursor of a game (C's tip), else `null`.
    #[wasm_bindgen(js_name = cursorTipJson)]
    pub fn cursor_tip_json(&mut self, prompt_id: &str, text: &str) -> String {
        serde_json::to_string(&self.session.cursor_tip(prompt_id, text)).unwrap_or_default()
    }

    /// The line over the map as a cursor opens with no tip.
    #[wasm_bindgen(js_name = cursorLine)]
    pub fn cursor_line(&self, text: &str) -> String {
        self.session.cursor_line(text)
    }

    /// C's text for an empty inventory, localized.
    #[wasm_bindgen(js_name = emptyInventoryText)]
    pub fn empty_inventory_text(&self) -> String {
        self.session.empty_inventory_text()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn original(bytes: &[u8]) -> Result<WasmRestore, String> {
        restore_inner(bytes, Ruleset::vanilla(), &RulesetRef::vanilla())
    }

    fn walk(s: &mut WasmGameSession) -> Vec<String> {
        let mut seen = Vec::new();
        for key in ["h", "j", "k", "l", ".", "s"].repeat(6) {
            s.command_json(&format!("\"{key}\""), "[]", 80);
            seen.push(s.screen_json() + &s.get_observation_json());
        }
        seen
    }

    #[test]
    fn a_pack_game_goes_on_as_if_it_was_never_saved() {
        let files = crate::packs::tests::hard_mode_files_json();
        let pack = WasmPack::from_files_impl(&files).unwrap();
        let mut kept = WasmGameSession::new_with_pack(7, "wizard", "human", "T", &pack).unwrap();
        walk(&mut kept);
        let saved = kept.save_bytes();
        let needs: serde_json::Value = serde_json::from_str(&save_ruleset_json(&saved)).unwrap();
        assert_eq!(needs["id"], "hard-mode");
        assert_eq!(needs["hash"], pack.hash());
        let line = original(&saved).err().unwrap();
        assert!(line.contains("\"hard-mode\", version 0.1.0"), "{line}");
        assert!(line.contains("the original rules, version "), "{line}");

        let (rs, rref) = pack.ruleset_and_ref();
        let mut back = restore_inner(&saved, rs, &rref)
            .unwrap()
            .take_session()
            .unwrap();
        assert_eq!(back.ruleset_hash(), kept.ruleset_hash());
        assert_eq!(back.bones_ruleset(), kept.bones_ruleset());
        assert_eq!(walk(&mut back), walk(&mut kept));
        assert_eq!(save_ruleset_json(b"junk"), "null");
    }

    #[test]
    fn a_comfort_game_keeps_its_rules_and_the_name_of_its_scores() {
        let pack = |file: &str| {
            let at = concat!(env!("CARGO_MANIFEST_DIR"), "/../../packs/examples/comfort");
            std::fs::read_to_string(format!("{at}/{file}")).unwrap()
        };
        let files = serde_json::json!({
            "pack.toml": pack("pack.toml"),
            "mechanics.toml": pack("mechanics.toml"),
        });
        let pack = WasmPack::from_files_impl(&files.to_string()).unwrap();
        let kept = WasmGameSession::new_with_pack(7, "wizard", "human", "T", &pack).unwrap();
        let (rules, of) = pack.ruleset_and_ref();
        let mut back = restore_inner(&kept.save_bytes(), rules, &of).unwrap();
        let back = back.take_session().unwrap();
        assert_eq!(back.key_command("'"), "\"explore\"");
        assert!(back.scores_ruleset().starts_with("comfort-"));
        assert_eq!(back.scores_ruleset(), pack.scores_ruleset());
        let original = WasmGameSession::new_with_character(7, "wizard", "human", "T").unwrap();
        assert_eq!(original.scores_ruleset(), "");
        assert_eq!(original.key_command("'"), "null");
    }

    #[test]
    fn save_and_restore_round_trip() {
        let mut s = WasmGameSession::new_with_character(7, "wizard", "human", "T").unwrap();
        let out: serde_json::Value =
            serde_json::from_str(&s.command_json("\"save\"", "[]", 80)).unwrap();
        assert!(out["reply"].to_string().contains("yn_function:save"));
        let out: serde_json::Value =
            serde_json::from_str(&s.command_json("\"save\"", r#"[{"YesNo":"y"}]"#, 80)).unwrap();
        let bytes: Vec<u8> =
            serde_json::from_value(out["reply"]["Saved"]["bytes"].clone()).unwrap();
        let mut r = original(&bytes).unwrap();
        assert!(!r.greeting_json().contains("[]"));
        let back = r.take_session().unwrap();
        assert_eq!(back.status_value(true, false)["name"], "T");
        assert!(r.take_session().is_err());
    }

    #[test]
    fn bad_bytes_give_the_engine_message() {
        let e = original(b"junk").err().unwrap();
        assert!(!e.is_empty());
    }

    #[test]
    fn fixed_lines_come_from_the_engine() {
        let s = WasmGameSession::new_with_character(7, "wizard", "human", "T").unwrap();
        assert_eq!(s.more_label(), "--More--");
        assert_eq!(s.empty_inventory_text(), "Not carrying anything.");
        assert!(s.welcome_json().contains('T'));
        let lines: Vec<String> = serde_json::from_str(&s.save_lines_json()).unwrap();
        assert_eq!(lines, ["Saving...", "Be seeing you..."]);
    }
}
