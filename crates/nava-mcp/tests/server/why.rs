//! The reason a client gives for a call: in the recording, and nowhere in the game.

use nava_mcp::{replay, Packs};
use serde_json::{json, Value};

use crate::client::{Client, Dir};

/// The recording of `game`, and the calls in it.
fn recorded(dir: &Dir, game: &str) -> (String, Vec<Value>) {
    let text = std::fs::read_to_string(dir.games().join(format!("{game}.record"))).unwrap();
    let lines = text
        .lines()
        .map(|l| serde_json::from_str::<Value>(l).unwrap());
    let calls = lines.filter_map(|l| l.get("call").cloned()).collect();
    (text, calls)
}

#[test]
fn a_reason_is_kept_with_its_call_and_changes_no_reply() {
    let dir = Dir::new();
    let mut c = Client::direct(&dir, true);
    let (told, silent) = (c.begin(7), c.begin(7));
    let why = "Кидаю зайве, щоб іти швидше.";
    let drop = c.ok(
        "command",
        json!({"game": told, "command": "drop", "why": why}),
    );
    let plain = c.ok("command", json!({"game": silent, "command": "drop"}));
    assert_eq!(drop["ask"], plain["ask"]);
    assert_eq!(drop["state"], plain["state"]);
    c.ok(
        "answer",
        json!({"game": told, "answers": [null], "why": "No, I need it."}),
    );
    c.ok(
        "command",
        json!({"game": told, "command": "search", "why": "  "}),
    );
    let (text, calls) = recorded(&dir, &told);
    assert_eq!(calls[0]["why"], why);
    assert_eq!(calls[1]["why"], "No, I need it.");
    assert!(
        calls[2].get("why").is_none(),
        "a blank reason is none: {}",
        calls[2]
    );
    replay(&text, &Packs::new(None, &[]).unwrap()).unwrap();
}

#[test]
fn a_branch_keeps_the_reasons() {
    let dir = Dir::new();
    let mut c = Client::direct(&dir, true);
    let game = c.begin(7);
    let args = json!({"game": game, "command": "search", "count": 3, "why": "A dead end."});
    let turn = c.ok("command", args)["state"]["turn"].as_u64().unwrap();
    let branch = c.ok("branch_game", json!({"game": game, "turn": turn}));
    let (_, calls) = recorded(&dir, branch["game"].as_str().unwrap());
    assert_eq!(calls[0]["why"], "A dead end.");
}

#[test]
fn a_reason_too_long_is_refused_before_the_command_runs() {
    let dir = Dir::new();
    let mut c = Client::direct(&dir, true);
    let game = c.begin(7);
    let call = |why: String| json!({"game": game, "command": "search", "why": why});
    let refused = c.call("command", call("я".repeat(501))).unwrap_err();
    assert!(refused.contains("500"), "{refused}");
    assert!(recorded(&dir, &game).1.is_empty());
    c.ok("command", call("я".repeat(500)));
    assert_eq!(recorded(&dir, &game).1.len(), 1);
}
