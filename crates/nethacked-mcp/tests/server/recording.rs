//! The recording of a game: played again, changed by hand, branched and gone on with.

use std::path::PathBuf;

use nethacked_agent::AgentSession;
use nethacked_mcp::{replay, Packs, Replayed};
use serde_json::{json, Value};

use crate::client::{binary, Client, Dir};

fn recording(dir: &Dir, game: &str) -> PathBuf {
    dir.games().join(format!("{game}.record"))
}

fn text(dir: &Dir, game: &str) -> String {
    std::fs::read_to_string(recording(dir, game)).unwrap()
}

fn played(dir: &Dir, game: &str) -> Result<Replayed, String> {
    replay(&text(dir, game), &Packs::new(None, &[]).unwrap())
}

/// Calls of every kind, the `n`th of a fixed row of them. Refusals are calls too.
fn call(c: &mut Client, game: &str, n: usize) {
    let ways = ["north", "east", "south", "west", "northeast", "southwest"];
    let mut command = |name: &str, answers: Value| {
        let args = json!({"game": game, "command": name, "answers": answers});
        let _ = c.call("command", args);
    };
    match n % 13 {
        0 => command("search", json!([])),
        1 => command("drop", json!([])),
        2 => drop(c.call("answer", json!({"game": game, "answers": [null]}))),
        3 => command("open", json!(["east"])),
        4 => command("pickup", json!([])),
        5 => command("look", json!([])),
        _ => command(ways[(n * 7 + n / 3) % ways.len()], json!([])),
    }
}

fn state(c: &mut Client, game: &str) -> Value {
    c.ok("observe", json!({"game": game}))["state"].clone()
}

/// A game of the binary, on the host's clock: some hundred calls, saved, the server
/// stopped and started in it.
fn long_game(dir: &Dir) -> String {
    let mut c = Client::stdio(dir, true);
    let new = json!({"seed": 7, "role": "valkyrie", "language": "uk", "options": ["!autopickup"]});
    let game = c.ok("new_game", new)["game"].as_str().unwrap().to_string();
    (0..80).for_each(|n| call(&mut c, &game, n));
    c.ok(
        "set_option",
        json!({"game": game, "option": "pickup_types:$"}),
    );
    c.ok("discoveries", json!({"game": game}));
    c.ok("command", json!({"game": game, "command": "save"}));
    (80..140).for_each(|n| call(&mut c, &game, n));
    drop(c);
    let mut c = Client::stdio(dir, true);
    // the stop comes while a question is open
    c.ok("command", json!({"game": game, "command": "drop"}));
    drop(c);
    let mut c = Client::stdio(dir, true);
    c.ok("answer", json!({"game": game, "answers": [null]}));
    (140..220).for_each(|n| call(&mut c, &game, n));
    game
}

#[test]
fn a_long_game_with_a_save_and_stops_is_played_again() {
    let dir = Dir::new();
    let game = long_game(&dir);
    let done = played(&dir, &game).unwrap();
    assert_eq!(done.unmarked, 0);
    assert!(done.turn > 50 && done.end.is_none(), "{done:?}");
    // the binary says the same, and writes nothing
    let file = recording(&dir, &game);
    let out = binary(&dir, &["replay", file.to_str().unwrap()])
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{said}");
    assert!(said.contains(&done.save), "{said}");
    assert!(text(&dir, &game).contains("\"load\""));
}

/// The number, in the file, of the first line with `part`.
fn line_with(recording: &str, part: &str) -> usize {
    recording.lines().position(|l| l.contains(part)).unwrap() + 1
}

#[test]
fn a_line_changed_by_hand_is_found() {
    let dir = Dir::new();
    let mut c = Client::direct(&dir, true);
    let game = c.begin(3);
    (0..30).for_each(|n| call(&mut c, &game, n));
    let whole = text(&dir, &game);
    let packs = Packs::new(None, &[]).unwrap();
    let number = line_with(&whole, "\"name\":\"search\"");
    let changed = whole.replacen("\"name\":\"search\"", "\"name\":\"inventory\"", 1);
    let why = replay(&changed, &packs).unwrap_err();
    assert!(why.starts_with(&format!("line {number} differs")), "{why}");
    let seed = whole.replacen("\"seed\":3", "\"seed\":4", 1);
    assert!(replay(&seed, &packs).unwrap_err().starts_with("line 1 "));
    let engine = whole.replacen("\"engine\":\"", "\"engine\":\"x", 1);
    let why = replay(&engine, &packs).unwrap_err();
    assert!(why.contains("recorded by engine"), "{why}");
    let pack = whole.replacen("\"hash\":\"", "\"hash\":\"x", 1);
    let why = replay(&pack, &packs).unwrap_err();
    assert!(why.contains("needs the rule pack"), "{why}");
    let lost = format!("{whole}{}\n", json!({"lost": {"why": "a full disk"}}));
    let why = replay(&lost, &packs).unwrap_err();
    assert!(why.contains("cannot be repeated: a full disk"), "{why}");
}

#[test]
fn a_branch_is_the_game_up_to_its_turn_and_scores_nothing() {
    let dir = Dir::new();
    let mut c = Client::direct(&dir, true);
    let game = c.begin(5);
    (0..20).for_each(|n| call(&mut c, &game, n));
    let then = state(&mut c, &game);
    let turn = then["turn"].as_u64().unwrap();
    (20..60).for_each(|n| call(&mut c, &game, n));
    let (now, old) = (state(&mut c, &game), text(&dir, &game));
    assert!(now["turn"].as_u64().unwrap() > turn);
    let reply = c.ok("branch_game", json!({"game": game, "turn": turn}));
    let branch = reply["game"].as_str().unwrap().to_string();
    assert_eq!(reply["branch"]["game"], game.as_str());
    assert_eq!(reply["branch"]["turn"], reply["state"]["turn"]);
    assert!(reply["state"]["turn"].as_u64().unwrap() <= turn);
    // the calls of the turn that was asked for, those that took no time among them
    assert_eq!(reply["state"]["map"], then["map"]);
    assert_eq!(state(&mut c, &game), now);
    assert_eq!(text(&dir, &game), old);
    let listed = c.ok("list_games", json!({}))["games"].clone();
    let listed = listed.as_array().unwrap();
    let line = listed.iter().find(|g| g["game"] == branch.as_str());
    assert_eq!(line.unwrap()["branch"]["game"], game.as_str());
    (0..10).for_each(|n| call(&mut c, &branch, n));
    let end = json!({"game": branch, "command": "quit", "answers": ["y", "q"]});
    assert_eq!(c.ok("command", end)["outcome"], "ended");
    assert!(!dir.0.join("record").exists() && !dir.0.join("xlogfile").exists());
    let done = played(&dir, &branch).unwrap();
    assert!(done.end.is_some(), "{done:?}");
    assert!(text(&dir, &branch).lines().next().unwrap().contains(&game));
    let past = c.call("branch_game", json!({"game": game, "turn": 100000}));
    assert!(past.unwrap_err().contains("has the turns"));
}

#[test]
fn an_end_is_played_again_against_the_record_it_had() {
    let dir = Dir::new();
    let mut c = Client::direct(&dir, true);
    for seed in [1, 2] {
        let game = c.begin(seed);
        call(&mut c, &game, 0);
        // the questions of the end come one by one, and are answered apart
        let asked = c.ok("command", json!({"game": game, "command": "quit"}));
        assert_eq!(asked["outcome"], "ask");
        let mut turn = c.ok("answer", json!({"game": game, "answers": ["y"]}));
        while turn["outcome"] == "ask" {
            turn = c.ok("answer", json!({"game": game, "answers": [null]}));
        }
        let done = played(&dir, &game).unwrap();
        assert_eq!(done.end.as_deref(), turn["end"]["how"].as_str());
        assert_eq!(done.points, turn["end"]["points"].as_i64());
    }
}

#[test]
fn a_server_that_died_goes_on_from_the_save_and_the_calls_after_it() {
    let dir = Dir::new();
    let mut c = Client::direct(&dir, true);
    let game = c.begin(9);
    (0..10).for_each(|n| call(&mut c, &game, n));
    let save = std::fs::read(dir.file(&game)).unwrap();
    (10..25).for_each(|n| call(&mut c, &game, n));
    let after = state(&mut c, &game);
    let whole = text(&dir, &game);
    drop(c);
    // as a server killed before its last writes leaves it, a line cut off at the end
    std::fs::write(dir.file(&game), save).unwrap();
    std::fs::write(recording(&dir, &game), format!("{whole}{{\"call\":")).unwrap();
    let mut c = Client::direct(&dir, true);
    assert_eq!(state(&mut c, &game)["turn"], after["turn"]);
    assert_eq!(state(&mut c, &game)["map"], after["map"]);
    (25..40).for_each(|n| call(&mut c, &game, n));
    let done = played(&dir, &game).unwrap();
    assert_eq!(done.turn, state(&mut c, &game)["turn"].as_u64().unwrap());
}

#[test]
fn the_bones_a_game_was_given_are_in_its_recording() {
    let dir = Dir::new();
    let rules = AgentSession::new(1).unwrap().bones_ruleset();
    let folder = dir.0.join("bones").join(rules);
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("D0.5"), "head\nbody").unwrap();
    let mut c = Client::direct(&dir, true);
    let game = c.begin(1);
    call(&mut c, &game, 0);
    std::fs::remove_file(folder.join("D0.5")).unwrap();
    call(&mut c, &game, 6);
    let whole = text(&dir, &game);
    assert!(whole.lines().next().unwrap().contains("head\\nbody"));
    assert!(whole.contains("[\"D0.5\",null]"), "{whole}");
    drop(c);
    played(&dir, &game).unwrap();
}

#[test]
fn a_staged_game_records_its_scene() {
    let dir = Dir::new();
    let mut c = Client::dev(&dir);
    let game = c.begin(1);
    let scene = json!({"items": [{"name": "apple"}]});
    c.ok("stage", json!({"game": game, "stage": scene}));
    let refused = c.call("stage", json!({"game": game, "stage": {"nothing": 1}}));
    assert!(refused.is_err());
    c.ok("command", json!({"game": game, "command": "search"}));
    assert!(text(&dir, &game).contains("\"stage\""));
    played(&dir, &game).unwrap();
}

/// Three potions quaffed by a count, with the server stopped before each answer or not.
fn quaffed(stops: bool) -> (Dir, String, Vec<(Value, Value)>) {
    let dir = Dir::new();
    let mut c = Client::stdio(&dir, true);
    let new = json!({"seed": 1, "role": "healer"});
    let game = c.ok("new_game", new)["game"].as_str().unwrap().to_string();
    c.ok(
        "command",
        json!({"game": game, "command": "quaff", "count": 3}),
    );
    let mut seen = Vec::new();
    for letter in ["f", "e", "e"] {
        if stops {
            drop(c);
            c = Client::stdio(&dir, true);
        }
        let reply = c.ok("answer", json!({"game": game, "answers": [letter]}));
        seen.push((reply["outcome"].clone(), reply["state"]["turn"].clone()));
    }
    drop(c);
    (dir, game, seen)
}

/// GR46-7: the rest of a count lives through a stop at the question of a later repeat.
#[test]
fn a_count_goes_on_after_a_game_is_closed_at_its_question() {
    let (_, _, open) = quaffed(false);
    let (dir, game, reopened) = quaffed(true);
    assert_eq!(reopened, open);
    assert_eq!(open[1].0, "ask", "{open:?}");
    assert_eq!(
        played(&dir, &game).unwrap().turn,
        open[2].1.as_u64().unwrap()
    );
}

/// GR46-9: a recording that stopped gives no branch past its end, and says it stopped.
#[cfg(unix)]
#[test]
fn a_stopped_recording_is_not_branched_past_its_end() {
    use std::os::unix::fs::PermissionsExt;
    let dir = Dir::new();
    let mut c = Client::direct(&dir, true);
    let game = c.begin(5);
    (0..5).for_each(|n| call(&mut c, &game, n));
    let last = state(&mut c, &game)["turn"].as_u64().unwrap();
    let mode = |bits| {
        let permissions = std::fs::Permissions::from_mode(bits);
        std::fs::set_permissions(recording(&dir, &game), permissions).unwrap();
    };
    let search = json!({"game": game, "command": "search"});
    mode(0o444);
    // a superuser writes all the same, and there is nothing to see
    if std::fs::OpenOptions::new()
        .append(true)
        .open(recording(&dir, &game))
        .is_ok()
    {
        return;
    }
    c.ok("command", search.clone());
    mode(0o644);
    for _ in 0..5 {
        c.ok("command", search.clone());
    }
    let now = state(&mut c, &game)["turn"].as_u64().unwrap();
    assert!(now > last, "{now} {last}");
    let why = c
        .call("branch_game", json!({"game": game, "turn": now}))
        .unwrap_err();
    assert!(why.contains(&format!("stops at turn {last}")), "{why}");
    c.ok("branch_game", json!({"game": game, "turn": last}));
    let why = played(&dir, &game).unwrap_err();
    assert!(why.contains("cannot be repeated"), "{why}");
}

/// Kicks by a count of three, begun while the mail comes off; `stops` as in [`quaffed`].
fn kicked(stops: bool) -> (Value, Value, Value) {
    let dir = Dir::new();
    let mut c = Client::stdio(&dir, true);
    let new = json!({"seed": 1, "role": "knight"});
    let game = c.ok("new_game", new)["game"].as_str().unwrap().to_string();
    let mail = json!({"game": game, "command": "takeoff", "answers": ["c"]});
    c.ok("command", mail);
    let kick = json!({"game": game, "command": "kick", "count": 3});
    let asked = c.ok("command", kick)["ask"]["kind"].clone();
    if stops {
        drop(c);
        c = Client::stdio(&dir, true);
    }
    let reply = c.ok("answer", json!({"game": game, "answers": ["east"]}));
    (
        asked,
        reply["outcome"].clone(),
        reply["state"]["turn"].clone(),
    )
}

/// GR47-1: a command that waited for the armor's delay keeps its count over a stop.
#[test]
fn a_count_behind_the_armors_delay_lives_through_a_stop() {
    let open = kicked(false);
    assert_eq!((&open.0, &open.1), (&json!("direction"), &json!("ask")));
    assert_eq!(kicked(true), open);
}

/// Walks west until a wall or the like stops her: the lines of the move that went nowhere.
fn bump(c: &mut Client, game: &str) -> Value {
    for _ in 0..80 {
        let args = json!({"game": game, "command": "west"});
        let turn = c.ok("command", args);
        if turn["moved"]["squares"] == 0 {
            return turn["messages"].clone();
        }
    }
    panic!("no wall to the west");
}

#[test]
fn a_game_of_the_server_tells_of_walls_after_a_restart_and_in_a_branch_too() {
    let dir = Dir::new();
    let mut c = Client::stdio(&dir, true);
    let game = c.begin(1);
    let told = bump(&mut c, &game);
    assert_eq!(told, json!(["It's a wall."]));
    let before = c.ok("observe", json!({"game": game}))["state"].clone();
    drop(c);
    let mut c = Client::stdio(&dir, true);
    let after = c.ok("observe", json!({"game": game}));
    assert_eq!(after["state"], before);
    assert_eq!(bump(&mut c, &game), told);
    let turn = before["turn"].as_u64().unwrap();
    let branch = c.ok("branch_game", json!({"game": game, "turn": turn}));
    let branch = branch["game"].as_str().unwrap().to_string();
    assert_eq!(bump(&mut c, &branch), told);
    // the client's word is kept, and recorded
    let off = json!({"game": game, "option": "!mention_walls"});
    c.ok("set_option", off);
    assert_eq!(bump(&mut c, &game), json!([]));
    drop(c);
    let mut c = Client::stdio(&dir, true);
    // the welcome back is in the first reply of a command
    c.ok("command", json!({"game": game, "command": "search"}));
    assert_eq!(bump(&mut c, &game), json!([]));
    let without = json!({"seed": 1, "role": "valkyrie", "options": ["!mention_walls"]});
    let quiet = c.ok("new_game", without)["game"]
        .as_str()
        .unwrap()
        .to_string();
    assert_eq!(bump(&mut c, &quiet), json!([]));
    drop(c);
    for id in [&game, &branch, &quiet] {
        played(&dir, id).unwrap();
    }
}
