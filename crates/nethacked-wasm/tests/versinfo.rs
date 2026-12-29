//! The menu of `versinfo` through the page's own menu (`WasmMenu`): rows ticked from the start,
//! ticks that say nothing, and one line when it is left.

use nethacked_wasm::{WasmGameSession, WasmMenu};
use serde_json::{json, Value};

fn read(text: &str) -> Value {
    serde_json::from_str(text).unwrap()
}

/// The menu the page is asked for next, and its rows.
fn menu(s: &mut WasmGameSession, answers: &str) -> (WasmMenu, Vec<Value>) {
    let out = read(&s.command_json("\"answer\"", answers, 80));
    let kind = &out["reply"]["Ask"]["kind"]["Menu"];
    let rows = kind["items"].as_array().unwrap_or_else(|| panic!("{out}"));
    let mode = kind["mode"].as_str().unwrap();
    let menu = WasmMenu::new(&kind["items"].to_string(), mode, 0).unwrap();
    (menu, rows.clone())
}

// C: options.c optfn_versinfo (do_handler), handler_versinfo
#[test]
fn the_page_ticks_unticks_confirms_and_escapes() {
    for (keys, line) in [
        (vec!["g", "Enter"], "changed to 3."),
        (vec!["g", "n", "Enter"], "changed to 2."),
        (vec!["1", "2", "4", "Enter"], "changed to 6."),
        (vec!["n", "Enter"], "not changed, still 1."),
        (vec!["g", "Escape"], "not changed, still 1."),
    ] {
        let mut s = WasmGameSession::new(4).unwrap();
        s.command_json("\"optionsfull\"", "[]", 80);
        let (_, rows) = menu(&mut s, "[]");
        let text = |r: &Value| r["text"].as_str().unwrap().starts_with("versinfo ");
        let at = rows.iter().position(text).unwrap();
        s.command_json("\"answer\"", &json!([{ "Menu": [at] }]).to_string(), 80);
        let (mut open, _) = menu(&mut s, "[]");
        let view = read(&open.view());
        assert_eq!(view["rows"][0]["ticked"], 0, "{view}");
        assert_eq!(view["rows"][1]["ticked"], Value::Null, "{view}");
        let last = keys.iter().map(|key| read(&open.key(key))).last().unwrap();
        assert_eq!(last["step"], "done", "{last}");
        let answers = json!([last["answer"]]).to_string();
        let out = s.command_json("\"answer\"", &answers, 80);
        let said = read(&out)["reply"]["Done"]["messages"].clone();
        assert_eq!(said, json!([format!("'versinfo' {line}")]), "{out}");
    }
}
