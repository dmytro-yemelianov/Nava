//! What a client may ask of a new game: the mode it is played in and the hero's name.

use serde_json::json;

use crate::client::{Client, Dir};

// C: options.c set_playmode; unixmain.c authorize_wizard_mode, wd_message
#[test]
fn no_client_plays_in_the_debug_mode() {
    let spelled: [&[&str]; 5] = [
        &["playmode:debug"],
        &["playmode=wizard"],
        &["PLAYMODE:Debug"],
        &["playm:debugging"],
        &["playmode:debug", "!autopickup"],
    ];
    for (options, dev) in spelled.iter().flat_map(|o| [(o, false), (o, true)]) {
        let dir = Dir::new();
        let mut c = match dev {
            true => Client::dev(&dir),
            false => Client::direct(&dir, true),
        };
        let new = json!({"seed": 1, "role": "valkyrie", "options": options});
        let begun = c.ok("new_game", new);
        let said = begun.to_string();
        for line in [
            "You cannot access debug (wizard) mode.",
            "Entering explore/discovery mode instead.",
        ] {
            assert!(said.contains(line), "{options:?}: {said}");
        }
        let shown = c.ok(
            "command",
            json!({"game": begun["game"], "command": "attributes"}),
        );
        let shown = shown.to_string();
        assert!(shown.contains("explore mode"), "{options:?}: {shown}");
        for told in [
            "debug mode",
            "Your luck is zero",
            "safely pray (",
            "hungry <",
        ] {
            assert!(!shown.contains(told), "{options:?}: {shown}");
        }
    }
}

#[test]
fn a_client_may_play_in_the_explore_mode() {
    let dir = Dir::new();
    let mut c = Client::direct(&dir, true);
    let new = json!({"seed": 1, "role": "valkyrie", "options": ["playmode:explore"]});
    let begun = c.ok("new_game", new).to_string();
    assert!(!begun.contains("You cannot access"), "{begun}");
    assert!(begun.contains("non-scoring"), "{begun}");
}

/// Quits the game of a hero called `name`: her lines of `xlogfile` and the dumplogs.
fn ended(name: &str) -> (String, usize) {
    let dir = Dir::new();
    let mut c = Client::direct(&dir, true);
    let begun = c.ok(
        "new_game",
        json!({"seed": 1, "role": "valkyrie", "name": name}),
    );
    let game = &begun["game"];
    let mut turn = c.ok("command", json!({"game": game, "command": "quit"}));
    while let Some(ask) = turn.get("ask") {
        let quit = ask["text"].as_str().unwrap().starts_with("Really quit");
        let answer = if quit { "y" } else { "n" };
        turn = c.ok("answer", json!({"game": game, "answers": [answer]}));
    }
    assert_eq!(turn["outcome"], "ended", "{turn}");
    assert!(!turn.to_string().contains("not written"), "{turn}");
    let logs = std::fs::read_dir(dir.0.join("dumplog")).map_or(0, |logs| logs.count());
    let lines = std::fs::read_to_string(dir.0.join("xlogfile")).unwrap();
    (lines, logs)
}

// C: topten.c writexlentry, whose fields a tab parts
#[test]
fn no_name_breaks_the_files_of_the_end() {
    let fields = |lines: &str| lines.split('\t').count();
    let (plain, _) = ended("Ann");
    let long = "Ї".repeat(300);
    for (name, kept) in [
        ("Ann\nBo", "Ann"),
        (
            "Ann\tpoints=9\tdeath=ascended",
            "Ann points=9 death=ascended",
        ),
        (&long, &long[..31 * 2]),
        (" \t", "Hero"),
    ] {
        let (lines, logs) = ended(name);
        assert_eq!((lines.lines().count(), logs), (1, 1), "{name:?}: {lines}");
        assert_eq!(fields(&lines), fields(&plain), "{name:?}: {lines}");
        assert!(lines.contains(&format!("\tname={kept}\t")), "{lines}");
    }
}
