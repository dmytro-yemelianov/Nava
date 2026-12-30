//! What a client may ask of a new game: the mode it is played in.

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
