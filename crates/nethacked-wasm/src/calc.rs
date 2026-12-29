//! The handbook's calculators of prices, spells and prayer (H1). The answers are the agent
//! crate's `calc`; here are the page's names for them.

use nethacked_agent::calc::{prayer, price, spell};
use wasm_bindgen::prelude::*;

fn answered(answer: Result<String, String>) -> Result<String, JsError> {
    answer.map_err(|e| JsError::new(&e))
}

/// The least and the most of each number of a price query, as JSON.
#[wasm_bindgen(js_name = priceLimits)]
pub fn price_limits() -> String {
    price::limits()
}

/// The types of item that a shop's price fits, as JSON; `query` is JSON too.
#[wasm_bindgen(js_name = priceCandidates)]
pub fn price_candidates(query: &str) -> Result<String, JsError> {
    answered(price::answer(query))
}

/// The least and the most of each number of a spell query, as JSON.
#[wasm_bindgen(js_name = spellLimits)]
pub fn spell_limits() -> String {
    spell::limits()
}

/// Every spell with its chance to fail, as JSON; `query` is JSON too.
#[wasm_bindgen(js_name = spellFailures)]
pub fn spell_failures(query: &str) -> Result<String, JsError> {
    answered(spell::answer(query))
}

/// The least and the most of each number of a prayer query, as JSON.
#[wasm_bindgen(js_name = prayerLimits)]
pub fn prayer_limits() -> String {
    prayer::limits()
}

/// What the prayer brings, as JSON; `query` is JSON too.
#[wasm_bindgen(js_name = prayerForecast)]
pub fn prayer_forecast(query: &str) -> Result<String, JsError> {
    answered(prayer::answer(query))
}
