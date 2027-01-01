//! A game watched while it is played.

use nava_mcp::{newest_recording, Call, Packs, Turn, Watched};
use serde_json::{json, Value};

use crate::client::{Client, Dir};

fn packs() -> Packs {
    Packs::new(None, &[]).unwrap()
}

/// All that is written by now.
fn rest(watched: &mut Watched) -> Vec<(Call, Option<Turn>)> {
    std::iter::from_fn(|| watched.next().unwrap()).collect()
}

fn same_state(c: &mut Client, game: &str, turn: &Turn) {
    let played = c.ok("observe", json!({ "game": game }))["state"].clone();
    let watched: Value = serde_json::to_value(&turn.state).unwrap();
    assert_eq!(played["turn"], watched["turn"]);
    assert_eq!(played["hero"], watched["hero"]);
    assert_eq!(played["status"], watched["status"]);
}

#[test]
fn a_watcher_sees_each_call_as_it_is_made() {
    let dir = Dir::new();
    let mut c = Client::direct(&dir, true);
    let game = c.begin(7);
    let packs = packs();
    let file = newest_recording(&dir.0).unwrap();
    let (mut watched, first) = Watched::open(&file, &packs).unwrap();
    same_state(&mut c, &game, &first);
    assert!(watched.next().unwrap().is_none(), "nothing is played yet");
    let why = "I wait for the dog.";
    let args = json!({"game": game, "command": "search", "count": 4, "why": why});
    c.ok("command", args);
    c.ok(
        "command",
        json!({"game": game, "command": "drop", "answers": [null]}),
    );
    let seen = rest(&mut watched);
    assert_eq!(seen.len(), 2);
    assert_eq!(seen[0].0.name, "search");
    assert_eq!(
        (seen[0].0.count, seen[0].0.why.as_deref()),
        (Some(4), Some(why))
    );
    assert_eq!((&seen[1].0.answers, &seen[1].0.why), (&vec![None], &None));
    same_state(&mut c, &game, seen[1].1.as_ref().unwrap());
    c.ok("command", json!({"game": game, "command": "search"}));
    assert_eq!(rest(&mut watched).len(), 1);
}

#[test]
fn a_watcher_goes_on_over_a_save_and_a_restart() {
    let dir = Dir::new();
    let mut c = Client::direct(&dir, true);
    let game = c.begin(7);
    let packs = packs();
    let file = newest_recording(&dir.0).unwrap();
    let (mut watched, _) = Watched::open(&file, &packs).unwrap();
    for stop in 0..3 {
        for command in ["search", "north", "save"] {
            let _ = c.call("command", json!({"game": game, "command": command}));
        }
        if stop == 1 {
            rest(&mut watched);
        }
        drop(c);
        c = Client::direct(&dir, true);
        c.ok("command", json!({"game": game, "command": "search"}));
        let last = rest(&mut watched).pop().unwrap();
        same_state(&mut c, &game, last.1.as_ref().unwrap());
    }
}

#[test]
fn a_line_half_written_waits_for_its_end() {
    let dir = Dir::new();
    let mut c = Client::direct(&dir, true);
    let game = c.begin(7);
    c.ok("command", json!({"game": game, "command": "search"}));
    let text = std::fs::read(newest_recording(&dir.0).unwrap()).unwrap();
    let copy = dir.0.join("copy.record");
    let part = text.len() - 20;
    std::fs::write(&copy, &text[..part]).unwrap();
    let packs = packs();
    let (mut watched, _) = Watched::open(&copy, &packs).unwrap();
    let before = rest(&mut watched).len();
    std::fs::write(&copy, &text).unwrap();
    rest(&mut watched);
    assert!(before <= 1);
    assert!(Watched::open(&dir.0.join("none.record"), &packs).is_err());
}
