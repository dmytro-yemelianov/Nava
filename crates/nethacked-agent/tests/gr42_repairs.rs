//! The repairs of gate 1's review in the session: the lines a message type hides as a game
//! starts or goes on, the menu of `force_invmenu`, and the keys bound to nothing.

use nethacked_agent::{AgentSession, Answer, Command, PromptKind, Reply};
use nethacked_data::roles::CharacterConfig;
use nethacked_sim::options::NewGameOptions;

/// 2026-11-24 00:00, a full moon.
const FULL: i64 = 1_795_478_400;

fn explorer(types: &[&str]) -> AgentSession {
    let mut start = NewGameOptions::default();
    start.set("playmode:explore");
    let mut s = AgentSession::new_with_options(7, CharacterConfig::default(), start).unwrap();
    for line in types {
        assert!(s.world_mut().add_message_type(line).accepted, "{line}");
    }
    s
}

// C: allmain.c moveloop_preamble, restore.c dorecover, unixmain.c wd_message: all plines
#[test]
fn a_hidden_line_is_not_said_as_a_game_starts_or_goes_on() {
    let restored = |types: &[&str]| {
        let bytes = explorer(types).save_bytes();
        let (mut s, greeting) = AgentSession::restore(&bytes).unwrap();
        (greeting.join("\n"), s.start_clock(FULL).join("\n"))
    };
    let (greeting, clock) = restored(&[]);
    assert!(greeting.contains("non-scoring"), "{greeting}");
    assert!(clock.contains("Full moon"), "{clock}");

    let hidden = ["hide \"Full moon\"", "hide \"non-scoring\""];
    let (greeting, clock) = restored(&hidden);
    assert!(!greeting.contains("non-scoring"), "{greeting}");
    assert_eq!(clock, "");
    assert_eq!(explorer(&hidden).start_clock(FULL), Vec::<String>::new());
}

// C: invent.c getobj under force_invmenu: only Escape says "Never mind."
#[test]
fn a_menu_of_items_closed_without_a_pick_says_nothing() {
    let mut s = AgentSession::new_with_character(3, CharacterConfig::default()).unwrap();
    assert!(s.set_option("force_invmenu").accepted);
    let mut closed = |answer: Answer| {
        let Reply::Ask(prompt) = s.command(Command::Drop, &[]) else {
            panic!("no list");
        };
        assert!(matches!(prompt.kind, PromptKind::Menu { .. }), "{prompt:?}");
        match s.command(Command::Drop, &[answer]) {
            Reply::Refused { message } => message,
            other => panic!("{other:?}"),
        }
    };
    assert_eq!(closed(Answer::Menu(vec![])), "");
    assert_eq!(closed(Answer::Cancel), "Never mind.");
}
