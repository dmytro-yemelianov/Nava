//! The form of a reply: the map and the things once, the charges, and the first reply of a
//! server that was started again.

use serde_json::{json, Value};

use crate::client::{Client, Dir};

#[test]
fn the_map_is_sent_when_it_changed_and_its_rows_are_numbered() {
    let dir = Dir::new();
    let mut c = Client::direct(&dir, true);
    let game = c.begin(1);
    let new = c.ok("observe", json!({"game": game}));
    let rows = new["state"]["map"].as_array().unwrap();
    let ruler = |n: usize| rows[n].as_str().unwrap();
    assert_eq!(ruler(0).len(), 83);
    assert!(ruler(0).starts_with("   00000000001111111111"), "{rows:?}");
    assert!(ruler(1).starts_with("   01234567890123456789"), "{rows:?}");
    for row in &rows[2..] {
        let row = row.as_str().unwrap();
        assert!(row[..2].trim().parse::<usize>().is_ok(), "{row}");
        assert!(!row.ends_with(' ') && row.len() > 3, "{row}");
    }
    let searched = c.ok("command", json!({"game": game, "command": "search"}));
    assert_eq!(searched["state"]["map"], "same", "{searched}");
    let again = c.ok("observe", json!({"game": game}));
    assert_eq!(again["state"]["map"], new["state"]["map"]);
}

fn squares(list: &Value) -> Vec<(u64, u64)> {
    let list = list.as_array().map(Vec::as_slice).unwrap_or_default();
    list.iter()
        .map(|t| (t["x"].as_u64().unwrap(), t["y"].as_u64().unwrap()))
        .collect()
}

#[test]
fn a_reply_lists_the_things_that_changed() {
    let dir = Dir::new();
    let mut c = Client::dev(&dir);
    let game = c.begin(1);
    let stage = json!({"terrain": [{"kind": "fountain", "dx": -3, "dy": 0}]});
    c.ok("stage", json!({"game": game, "stage": stage}));
    let all = c.ok("observe", json!({"game": game}));
    let listed = squares(&all["state"]["things"]);
    assert!(!listed.is_empty(), "{all}");
    let same = c.ok("command", json!({"game": game, "command": "look"}));
    assert_eq!(same["state"]["things"], json!([]), "{same}");
    let stage = json!({"terrain": [{"kind": "sink", "dx": -3, "dy": 0}]});
    let changed = c.ok("stage", json!({"game": game, "stage": stage}));
    assert!(
        !squares(&changed["state"]["things"]).is_empty(),
        "{changed}"
    );
    let full = c.ok("observe", json!({"game": game}));
    assert_eq!(squares(&full["state"]["things"]).len(), listed.len());
}

#[test]
fn a_thing_that_moved_is_listed_where_it_stands_and_its_old_square_is_gone() {
    let dir = Dir::new();
    let mut c = Client::direct(&dir, true);
    let game = c.begin(1);
    let mut held = squares(&c.ok("observe", json!({"game": game}))["state"]["things"]);
    let mut left = 0;
    for _ in 0..30 {
        let turn = c.ok("command", json!({"game": game, "command": "search"}));
        let gone = squares(&turn["state"]["gone"]);
        left += gone.len();
        held.retain(|at| !gone.contains(at));
        held.extend(squares(&turn["state"]["things"]));
        held.sort_unstable();
        held.dedup();
        let mut all = squares(&c.ok("observe", json!({"game": game}))["state"]["things"]);
        all.sort_unstable();
        // what a client keeps by these rules is what there is
        assert_eq!(held, all, "{turn}");
    }
    assert!(left > 0, "nothing moved");
}

#[test]
fn another_level_has_its_whole_list_and_nothing_gone() {
    let dir = Dir::new();
    let mut c = Client::dev(&dir);
    let game = c.begin(1);
    let before = c.ok("observe", json!({"game": game}));
    assert!(!squares(&before["state"]["things"]).is_empty(), "{before}");
    let stage = json!({"goto": "oracle"});
    let there = c.ok("stage", json!({"game": game, "stage": stage}));
    assert!(there["state"].get("gone").is_none(), "{there}");
    let all = c.ok("observe", json!({"game": game}));
    assert_eq!(there["state"]["things"], all["state"]["things"]);
}

#[test]
fn a_wand_has_charges_and_no_enchantment() {
    let dir = Dir::new();
    let mut c = Client::direct(&dir, true);
    let new = c.ok("new_game", json!({"seed": 1, "role": "wizard"}));
    let rows = c.ok("inventory", json!({"game": new["game"]}));
    let rows = rows["rows"].as_array().unwrap();
    let wand = rows
        .iter()
        .find(|r| r["text"].as_str().unwrap().contains("wand"));
    let wand = wand.expect("a wizard's wand");
    assert!(wand["charges"].as_i64().unwrap() > 0, "{wand}");
    assert!(wand["enchantment"].is_null(), "{wand}");
    let robe = rows
        .iter()
        .find(|r| r["text"].as_str().unwrap().contains("cloak"));
    assert!(robe.expect("a cloak")["charges"].is_null(), "{rows:?}");
}

#[test]
fn the_first_reply_after_a_restart_is_a_full_one() {
    let dir = Dir::new();
    let mut c = Client::stdio(&dir, true);
    let game = c.begin(1);
    let searched = c.ok("command", json!({"game": game, "command": "search"}));
    assert_eq!(searched["state"]["map"], "same");
    drop(c);
    let mut c = Client::stdio(&dir, true);
    let first = c.ok("command", json!({"game": game, "command": "search"}));
    assert!(first["state"]["map"].is_array(), "{first}");
    assert!(first["state"].get("gone").is_none(), "{first}");
}
