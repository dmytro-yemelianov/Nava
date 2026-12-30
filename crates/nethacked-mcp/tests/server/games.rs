//! The games of a directory: what a stop, a second server, a bad disk and a bad file do.

use serde_json::json;

use crate::client::{config, Client, Dir};
use nethacked_mcp::{Games, Packs};

#[test]
fn a_server_stopped_in_a_game_goes_on_with_it() {
    let dir = Dir::new();
    let mut c = Client::stdio(&dir, true);
    let game = c.begin(1);
    c.ok("command", json!({"game": game, "command": "search"}));
    let before = c.ok("observe", json!({"game": game}));
    drop(c);
    let mut c = Client::stdio(&dir, true);
    let after = c.ok("observe", json!({"game": game}));
    assert_eq!(after["state"], before["state"]);
}

#[test]
fn a_server_stopped_in_a_question_asks_it_again() {
    let dir = Dir::new();
    let mut c = Client::direct(&dir, true);
    let game = c.begin(1);
    // a question of the command path, and one of two steps with one answer given
    let asked = c.ok("command", json!({"game": game, "command": "drop"}));
    drop(c);
    let mut c = Client::direct(&dir, true);
    let again = c.ok("observe", json!({"game": game}));
    assert_eq!(again["ask"], asked["ask"]);
    let done = c.ok("answer", json!({"game": game, "answers": ["b"]}));
    assert!(done.to_string().contains("drop"), "{done}");
    let rows = c.ok("inventory", json!({"game": game}));
    assert!(!rows.to_string().contains("\"b\""), "dropped once: {rows}");
}

#[test]
fn a_killed_server_loses_no_command() {
    let dir = Dir::new();
    let mut c = Client::direct(&dir, true);
    let game = c.begin(1);
    c.ok("command", json!({"game": game, "command": "search"}));
    let before = c.ok("observe", json!({"game": game}));
    // the game and its recording as a killed server leaves them, with no close: on a slow
    // disk the game's file is behind, and the recording has the rest
    let other = Dir::new();
    std::fs::create_dir_all(other.games()).unwrap();
    let recording = |dir: &Dir| dir.file(&game).with_extension("record");
    std::fs::copy(dir.file(&game), other.file(&game)).unwrap();
    std::fs::copy(recording(&dir), recording(&other)).unwrap();
    let mut d = Client::direct(&other, true);
    let after = d.ok("observe", json!({"game": game}));
    assert_eq!(after["state"], before["state"]);
}

/// On a slow disk the file may be behind only while the recording has the rest.
#[cfg(unix)]
#[test]
fn a_game_whose_recording_stopped_is_written_after_each_command() {
    use std::os::unix::fs::PermissionsExt;
    let dir = Dir::new();
    let mut slow = config(&dir, false);
    slow.costly = std::time::Duration::ZERO;
    let games = Box::new(Games::new(slow).unwrap());
    let mut c = Client::new(crate::client::Transport::Direct(games), true);
    let game = c.begin(1);
    let search = json!({"game": game, "command": "search"});
    let written = || std::fs::read(dir.file(&game)).unwrap();
    let old = written();
    c.ok("command", search.clone());
    assert_eq!(written(), old, "the recording has it");
    let recording = dir.file(&game).with_extension("record");
    let read_only = std::fs::Permissions::from_mode(0o444);
    std::fs::set_permissions(&recording, read_only).unwrap();
    let superuser = std::fs::OpenOptions::new().append(true).open(&recording);
    if superuser.is_ok() {
        return;
    }
    c.ok("command", search.clone());
    let stopped = written();
    assert_ne!(stopped, old);
    c.ok("command", search);
    assert_ne!(written(), stopped);
}

#[test]
fn a_second_server_on_the_directory_is_refused() {
    let dir = Dir::new();
    let first = Games::new(config(&dir, false)).unwrap();
    let why = Games::new(config(&dir, false)).err().expect("a lock");
    assert!(why.contains("another server"), "{why}");
    let out = crate::client::binary(&dir, &[]).output().unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("another server"));
    drop(first);
    assert!(Games::new(config(&dir, false)).is_ok());
}

#[test]
fn more_games_than_are_open_at_once_are_all_kept() {
    let dir = Dir::new();
    let mut c = Client::direct(&dir, true);
    let games: Vec<String> = (0..20).map(|seed| c.begin(seed)).collect();
    let mut states = Vec::new();
    for game in &games {
        // (a monster next to the hero makes `search` refuse, as C's `safe_wait`)
        c.ok("command", json!({"game": game, "command": "search"}));
        states.push(c.ok("observe", json!({"game": game}))["state"].clone());
    }
    for (game, state) in games.iter().zip(states) {
        assert_eq!(c.ok("observe", json!({"game": game}))["state"], state);
    }
    let listed = c.ok("list_games", json!({}));
    assert_eq!(listed["games"].as_array().unwrap().len(), 20);
}

#[test]
fn a_broken_save_is_said_and_left_as_it_is() {
    let dir = Dir::new();
    let mut c = Client::direct(&dir, true);
    let game = c.begin(1);
    drop(c);
    let whole = std::fs::read(dir.file(&game)).unwrap();
    let newline = whole.iter().position(|&b| b == b'\n').unwrap();
    for broken in [&b"nonsense"[..], &whole[..newline + 40]] {
        std::fs::write(dir.file(&game), broken).unwrap();
        let mut c = Client::direct(&dir, true);
        let why = c.call("observe", json!({"game": game})).unwrap_err();
        assert!(why.contains("cannot be opened"), "{why}");
        c.ok("list_games", json!({}));
        assert_eq!(std::fs::read(dir.file(&game)).unwrap(), broken);
    }
}

/// Unix: a directory that cannot be written to stands for a full disk too, the write
/// beside the file failing the same way.
#[cfg(unix)]
#[test]
fn a_game_that_cannot_be_written_is_kept_and_said() {
    use std::os::unix::fs::PermissionsExt;
    let dir = Dir::new();
    let mut c = Client::direct(&dir, true);
    let game = c.begin(1);
    let mode = |m| {
        let p = std::fs::Permissions::from_mode(m);
        std::fs::set_permissions(dir.games(), p).unwrap();
    };
    let old = std::fs::read(dir.file(&game)).unwrap();
    mode(0o500);
    let turn = c.ok("command", json!({"game": game, "command": "search"}));
    let why = c.call("new_game", json!({})).unwrap_err();
    let saved = c.call(
        "command",
        json!({"game": game, "command": "save", "answers": ["y"]}),
    );
    let still = c.ok("observe", json!({"game": game}));
    mode(0o700);
    assert!(turn.to_string().contains("could not be written"), "{turn}");
    assert!(why.contains("could not be written"), "{why}");
    assert!(saved.unwrap_err().contains("stays open"));
    assert_eq!(still["state"]["turn"], 2);
    assert_eq!(std::fs::read(dir.file(&game)).unwrap(), old);
    drop(c);
    let mut c = Client::direct(&dir, true);
    let after = c.ok("observe", json!({"game": game}));
    assert_eq!(after["state"]["turn"], 2, "written at the close");
    assert_eq!(
        c.ok("list_games", json!({}))["games"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn a_game_over_keeps_its_last_reply_and_is_recorded() {
    let dir = Dir::new();
    let mut c = Client::direct(&dir, true);
    let game = c.begin(1);
    let mut turn = c.ok("command", json!({"game": game, "command": "quit"}));
    let mut asked = 0;
    while turn.get("ask").is_some() {
        // a server stopped among the questions of the end goes on with them
        asked += 1;
        if asked == 2 {
            drop(c);
            c = Client::direct(&dir, true);
            assert_eq!(c.ok("observe", json!({"game": game}))["ask"], turn["ask"]);
        }
        let kind = turn["ask"]["text"].as_str().unwrap();
        let answer = match kind.starts_with("Really quit") {
            true => "y",
            false => "n",
        };
        turn = c.ok("answer", json!({"game": game, "answers": [answer]}));
    }
    assert!(asked >= 2, "{asked}");
    assert_eq!(turn["outcome"], "ended", "{turn}");
    assert!(turn["end"]["how"].is_string());
    let turn = c.ok("observe", json!({"game": game}));
    drop(c);
    // a score of no points stays off the record (C topten.c, POINTSMIN)
    assert!(dir.0.join("record").exists());
    assert!(std::fs::read_to_string(dir.0.join("xlogfile"))
        .unwrap()
        .contains("Hero"));
    let mut c = Client::direct(&dir, true);
    assert_eq!(c.ok("observe", json!({"game": game})), turn);
    let listed = c.ok("list_games", json!({}));
    assert_eq!(listed["games"][0]["over"], true);
    let more = c.ok("command", json!({"game": game, "command": "search"}));
    assert_eq!(more["outcome"], "refused", "{more}");
}

#[test]
fn a_save_under_a_pack_opens_under_the_same_pack_only() {
    let dir = Dir::new();
    let example = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../packs/examples/hard-mode"
    );
    let installed = dir.0.join("packs");
    let pack = nethacked_pack::install_pack(example.as_ref(), &installed, false).unwrap();
    let with = |packs| {
        let mut config = config(&dir, false);
        config.packs = Packs::new(packs, &[]).unwrap();
        let games = Games::new(config).unwrap();
        Client::new(crate::client::Transport::Direct(Box::new(games)), true)
    };
    let mut c = with(Some(installed.clone()));
    let new = c.ok("new_game", json!({"seed": 1, "pack": pack.id}));
    let game = new["game"].as_str().unwrap().to_string();
    assert_eq!(
        c.ok("list_games", json!({}))["games"][0]["pack"],
        json!(pack.id)
    );
    drop(c);
    let mut c = with(Some(installed));
    c.ok("observe", json!({"game": game}));
    drop(c);
    let mut c = with(None);
    let why = c.call("observe", json!({"game": game})).unwrap_err();
    assert!(
        why.contains(&pack.id) && why.contains("not installed"),
        "{why}"
    );
}

// C: allmain.c moveloop_core reads no command while the armor's delay runs
#[test]
fn a_page_opened_while_the_armor_comes_off_can_be_left() {
    for command in ["?", "options", "optionsfull"] {
        let dir = Dir::new();
        let mut c = Client::direct(&dir, true);
        let game = c.ok("new_game", json!({"seed": 1, "role": "barbarian"}));
        let game = game["game"].as_str().unwrap().to_string();
        // the delay is played in the call that takes the armor off
        let taken = c.ok(
            "command",
            json!({"game": game, "command": "takeoff", "answers": ["c"]}),
        );
        let turn = taken["state"]["turn"].as_u64().unwrap();
        let page = c.ok("command", json!({"game": game, "command": command}));
        assert!(page.get("ask").is_some(), "{command}: {page}");
        let left = c.ok("answer", json!({"game": game, "answers": [null]}));
        assert!(left.get("ask").is_none(), "{command}: {left}");
        assert!(turn > 1, "{taken}");
        assert_eq!(left["state"]["turn"].as_u64().unwrap(), turn, "{left}");
        c.ok("command", json!({"game": game, "command": "search"}));
    }
}

#[test]
fn explore_is_a_move_of_a_comfort_game_alone() {
    let dir = Dir::new();
    let example = concat!(env!("CARGO_MANIFEST_DIR"), "/../../packs/examples/comfort");
    let mut config = config(&dir, false);
    config.packs = Packs::new(None, &[example.into()]).unwrap();
    let games = Games::new(config).unwrap();
    let mut c = Client::new(crate::client::Transport::Direct(Box::new(games)), true);
    let new = |c: &mut Client, args| c.ok("new_game", args)["game"].clone();
    let comfort = new(&mut c, json!({"seed": 1, "pack": "comfort"}));
    let turn = c.ok("command", json!({"game": comfort, "command": "explore"}));
    assert_eq!(turn["outcome"], "done", "{turn}");
    assert!(turn["moved"]["squares"].is_u64(), "{turn}");
    assert!(turn["moved"].get("short_of").is_none(), "{turn}");

    let vanilla = new(&mut c, json!({"seed": 1}));
    let turn = c.ok("command", json!({"game": vanilla, "command": "explore"}));
    assert_eq!(turn["outcome"], "refused", "{turn}");
    assert_eq!(turn["messages"][0], "#explore: unknown extended command.");
}

#[test]
fn a_comfort_game_keeps_scores_of_its_own_and_its_rules_when_opened_again() {
    let dir = Dir::new();
    let example = concat!(env!("CARGO_MANIFEST_DIR"), "/../../packs/examples/comfort");
    let open = || {
        let mut config = config(&dir, false);
        config.packs = Packs::new(None, &[example.into()]).unwrap();
        let games = Games::new(config).unwrap();
        Client::new(crate::client::Transport::Direct(Box::new(games)), true)
    };
    let mut c = open();
    let game = c.ok("new_game", json!({"seed": 1, "pack": "comfort"}))["game"].clone();
    drop(c);
    let mut c = open();
    let turn = c.ok("command", json!({"game": game, "command": "explore"}));
    assert_eq!(turn["outcome"], "done", "{turn}");
    c.ok(
        "command",
        json!({"game": game, "command": "quit", "answers": ["y"]}),
    );
    let mut turn = c.ok("observe", json!({"game": game}));
    while turn.get("ask").is_some() {
        turn = c.ok("answer", json!({"game": game, "answers": [null]}));
    }
    assert_eq!(turn["outcome"], "ended", "{turn}");
    drop(c);
    let scores: Vec<_> = std::fs::read_dir(dir.0.join("scores")).unwrap().collect();
    assert_eq!(scores.len(), 1);
    let own = scores[0].as_ref().unwrap().path();
    let name = own.file_name().unwrap().to_string_lossy().into_owned();
    assert!(name.starts_with("comfort-"), "{name}");
    assert!(std::fs::read_to_string(own.join("xlogfile"))
        .unwrap()
        .contains("Hero"));
    assert!(!dir.0.join("xlogfile").exists());
    assert!(!dir.0.join("record").exists());
}
