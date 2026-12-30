use nethacked_agent::{command_for_name, unknown_command_text, AgentSession};
use nethacked_data::commands::EXT_COMMANDS;
use nethacked_mcp::{Outcome, Seat};
use nethacked_types::Locale;

use crate::support::{answer, asked, letter, row, run, said, save, seat, texts};

#[test]
fn every_name_of_a_command_and_the_eight_directions_are_taken() {
    let names = EXT_COMMANDS.iter().map(|c| c.name);
    let names = names.filter(|name| command_for_name(name).is_some());
    let ways = [
        "north",
        "northeast",
        "east",
        "southeast",
        "south",
        "southwest",
        "west",
        "northwest",
    ];
    for name in names.chain(ways) {
        let turn = run(&mut seat(""), name);
        let unknown = unknown_command_text(name, Locale::En);
        assert!(!turn.messages.contains(&unknown), "{name}");
    }
}

#[test]
fn a_direction_as_a_command_moves_the_hero() {
    let mut s = seat("");
    let from = s.observe().state.hero;
    let turn = run(&mut s, "west");
    assert_eq!(turn.outcome, Outcome::Done);
    assert_eq!(turn.state.hero.x, from.x - 1);
}

#[test]
fn a_name_that_is_none_is_refused_in_the_words_of_c() {
    let mut s = seat("");
    run(&mut s, "pray");
    let turn = run(&mut s, "dance");
    assert_eq!(turn.outcome, Outcome::Refused);
    assert_eq!(turn.messages, [unknown_command_text("dance", Locale::En)]);
    // the question stays: nothing was typed
    assert!(turn.ask.is_some());
}

#[test]
fn a_count_and_the_m_prefix_are_typed_before_the_command() {
    let mut s = seat("");
    let turn = s.command("search", Some(12), false, &[]);
    assert_eq!(turn.state.turn, 13);
    let turn = s.command("search", None, true, &[]);
    assert_eq!(turn.state.turn, 14);
    // as a key: a command that takes no `m` refuses it
    let turn = s.command("pray", None, true, &[]);
    assert_eq!(turn.outcome, Outcome::Refused);
    assert!(turn.ask.is_none() && !turn.messages.is_empty(), "{turn:?}");
}

#[test]
fn a_dropped_question_takes_its_count_along() {
    let mut s = seat("");
    let turn = s.command("drop", Some(3), false, &[]);
    asked(&turn);
    assert_eq!(run(&mut s, "search").outcome, Outcome::Refused);
    assert!(s.answer(&[None]).ask.is_none());
    let turn = run(&mut s, "search");
    assert_eq!(turn.state.turn, 2);
    assert!(turn.ask.is_none());
}

#[test]
fn whatis_asks_and_look_and_fight_act() {
    let mut s = seat(r#"{"monsters":[{"name":"jackal","dx":-1,"dy":0}]}"#);
    let turn = run(&mut s, "whatis");
    asked(&turn);
    let turn = s.answer(&[None]);
    assert!(turn.ask.is_none(), "{turn:?}");
    let turn = run(&mut s, "look");
    assert!(!turn.messages.is_empty());
    let turn = s.command("fight", None, false, &texts(&["west"]));
    assert_eq!(turn.outcome, Outcome::Done);
    assert!(said(&turn).contains("jackal"), "{}", said(&turn));
    assert_eq!(turn.state.turn, 2);
}

#[test]
fn travel_goes_to_a_square() {
    let mut s = seat("");
    let from = s.observe().state.hero;
    let turn = run(&mut s, "travel");
    asked(&turn);
    let to = format!("{},{}", from.x - 3, from.y - 1);
    let turn = answer(&mut s, &to);
    assert_eq!(format!("{},{}", turn.state.hero.x, turn.state.hero.y), to);
}

#[test]
fn save_closes_the_game_with_its_file() {
    let mut s = seat("");
    let turn = run(&mut s, "save");
    asked(&turn);
    let turn = answer(&mut s, "y");
    assert_eq!(turn.outcome, Outcome::Saved);
    assert!(said(&turn).contains("Be seeing you"));
    let (back, _) = AgentSession::restore(s.saved().unwrap()).unwrap();
    assert_eq!(back.view().turn(), 1);
    assert_eq!(run(&mut s, "search").outcome, Outcome::Refused);
    assert_eq!(s.observe().outcome, Outcome::Saved);
}

#[test]
fn the_lists_are_those_of_the_game() {
    let mut s = seat("");
    let spear = row(&s, "spear");
    assert_eq!(letter(&s, "spear"), spear.letter.unwrap());
    assert!(s.discoveries().iter().any(|r| r.text.contains("shield")));
    let turn = run(&mut s, "look");
    let line = turn.messages.last().expect("a line");
    assert!(s.messages().iter().any(|m| m.contains(line.as_str())));
}

#[test]
fn a_window_of_a_command_comes_with_its_reply() {
    let mut s = seat("");
    for name in ["attributes", "conduct"] {
        let turn = run(&mut s, name);
        assert!(turn.ask.is_none(), "{turn:?}");
        assert!(!turn.windows[0].lines.is_empty(), "{name}: {turn:?}");
        assert_eq!(turn.state.turn, 1);
    }
}

#[test]
fn a_restored_game_asks_what_its_engine_waits_on() {
    let mut s = seat(r#"{"items":[{"name":"wand of wishing","spe":3}]}"#);
    let wand = letter(&s, "wand");
    let asked_then = s.command("zap", None, false, &texts(&[&wand])).ask;
    let (back, _) = AgentSession::restore(&save(&mut s)).unwrap();
    let turn = Seat::new("g", back).observe();
    assert_eq!(turn.outcome, Outcome::Ask);
    assert_eq!(turn.ask, asked_then);
}
