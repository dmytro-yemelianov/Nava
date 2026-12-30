//! Wasm `step` takes the names of the talk, travel and bill actions, as the other APIs do.

use nethacked_agent::step_names::M5C_STEP_ACTIONS;
use nethacked_wasm::WasmGameSession;

#[test]
fn step_knows_the_talk_travel_and_bill_names() {
    let mut game = WasmGameSession::new(5).unwrap();
    for name in M5C_STEP_ACTIONS {
        let (arg, at) = match *name {
            "travel" => (None, Some(3)),
            _ => (Some("east".into()), None),
        };
        let out = game.step(name, arg, at, at);
        assert!(!out.starts_with("{\"error\""), "{name}: {out}");
    }
}

/// GR1-24: half a position is an error, and so is a word for an item's index.
#[test]
fn step_refuses_half_a_position_and_a_word_for_an_index() {
    let mut game = WasmGameSession::new(5).unwrap();
    for (x, y) in [(Some(14), None), (None, Some(9))] {
        let out = game.step("call_floor", Some("odd".into()), x, y);
        assert!(out.contains("x and y go together"), "{out}");
    }
    let out = game.step("call_floor", Some("odd".into()), Some(14), Some(9));
    assert!(!out.starts_with("{\"error\""), "{out}");
    let out = game.step("eat", Some("three".into()), None, None);
    assert!(out.contains("index must be a number"), "{out}");
}
