//! The question of the hero's name for the page (C `tty_askname`): the engine's rule of what a
//! name is made of, and its words.

use nethacked_i18n::Messages;
use nethacked_types::Locale;
use wasm_bindgen::prelude::*;

/// What is kept of the typed line.
#[wasm_bindgen(js_name = asknameLine)]
pub fn askname_line(line: &str) -> String {
    nethacked_sim::askname::askname_line(line)
}

/// Whether the answer names a hero, so that C asks no more.
#[wasm_bindgen(js_name = asknameTakes)]
pub fn askname_takes(line: &str) -> bool {
    nethacked_sim::askname::askname_takes(line)
}

/// `["Who are you? ", "Enter a name for your character..."]` in the page's language.
#[wasm_bindgen(js_name = asknameTextsJson)]
pub fn askname_texts_json(lang: &str) -> String {
    let locale = Locale::parse(lang);
    let texts = [
        Messages::who_are_you(locale),
        Messages::enter_a_name(locale),
    ];
    serde_json::to_string(&texts).unwrap_or_else(|_| "[]".into())
}
