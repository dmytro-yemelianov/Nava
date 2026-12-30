//! What a reply tells: the turns a busy hero plays, the open question, the answers taken,
//! and what came of a movement.

use nethacked_agent::AgentSession;
use nethacked_data::{CharacterConfig, RoleId};
use nethacked_mcp::{Outcome, Seat, Turn};

use crate::support::{answer, asked, letter, run, said, seat, texts};

fn command(seat: &mut Seat, name: &str, answers: &[&str]) -> Turn {
    seat.command(name, None, false, &texts(answers))
}

#[test]
fn armor_is_put_on_in_the_call_that_asks_for_it() {
    let mut s = seat(r#"{"items":[{"name":"ring mail"}]}"#);
    let mail = letter(&s, "ring mail");
    let turn = command(&mut s, "wear", &[&mail]);
    assert_eq!(turn.outcome, Outcome::Done, "{turn:?}");
    assert!(said(&turn).contains("You finish your dressing"), "{turn:?}");
    let now = turn.state.turn;
    // the next command is read and run
    assert_eq!(run(&mut s, "search").state.turn, now + 1);
}

#[test]
fn a_prayer_ends_in_the_call_that_began_it() {
    let mut s = seat("");
    let turn = command(&mut s, "pray", &["y"]);
    assert!(said(&turn).contains("You finish your prayer."), "{turn:?}");
    assert!(turn.state.turn >= 4, "{turn:?}");
}

#[test]
fn nothing_runs_while_a_question_is_open() {
    let mut s = seat(r#"{"items":[{"name":"ring of protection"}]}"#);
    let ring = letter(&s, "ring");
    for (name, answers) in [("puton", vec![ring.as_str()]), ("droptype", vec![])] {
        let question = asked(&command(&mut s, name, &answers)).to_string();
        let turn = command(&mut s, "search", &["y"]);
        assert_eq!(turn.outcome, Outcome::Refused, "{turn:?}");
        assert_eq!(
            turn.messages,
            [
                "A question is open, so `search` was not run. Answer it with `answer`; \
              `answer [null]` leaves it."
            ]
        );
        assert_eq!(turn.ask.unwrap().text, question);
        assert_eq!(turn.unused, texts(&["y"]));
        assert_eq!(turn.state.turn, 1);
        assert_eq!(s.answer(&[None]).outcome, Outcome::Done);
    }
}

#[test]
fn leaving_a_question_or_saying_no_is_done() {
    let mut s = seat("");
    for name in ["kick", "eat", "pray"] {
        let turn = run(&mut s, name);
        if turn.ask.is_some() {
            assert_eq!(s.answer(&[None]).outcome, Outcome::Done, "{name}");
        }
    }
    assert_eq!(command(&mut s, "pray", &["n"]).outcome, Outcome::Done);
}

#[test]
fn the_answers_given_ahead_are_listed_with_their_questions() {
    let mut s = seat(r#"{"items":[{"name":"dagger","qty":3}]}"#);
    let dagger = letter(&s, "3 +0 daggers");
    let turn = command(&mut s, "throw", &[&dagger, "west", "spare"]);
    let used: Vec<_> = turn.used.iter().map(|u| u.answer.clone()).collect();
    assert_eq!(used, texts(&[&dagger, "west"]), "{turn:?}");
    assert!(
        turn.used[1].question.contains("In what direction?"),
        "{turn:?}"
    );
    assert_eq!(turn.unused, texts(&["spare"]));
    let hero = turn.state.hero;
    let square = format!("{},{}", hero.x + 1, hero.y);
    let turn = command(&mut s, "travel", &[&square, "."]);
    assert_eq!(turn.used.len(), 2, "{turn:?}");
    assert!(!said(&turn).contains("Where do you want"), "{turn:?}");
}

#[test]
fn a_square_is_given_by_the_keys_of_the_cursor_too() {
    let mut s = seat("");
    let start = run(&mut s, "search").state.hero;
    let turn = command(&mut s, "travel", &["nowhere"]);
    assert!(turn.ask.is_some() && said(&turn).contains("a square x,y"));
    assert_eq!(turn.unused, texts(&["nowhere"]));
    s.answer(&[None]);
    let away = ["east", "west", "north", "south"]
        .iter()
        .map(|way| run(&mut s, way).state.hero)
        .find(|&at| at != start)
        .expect("a way out of the square");
    assert_ne!(away, start);
    // she started on the staircase up
    let turn = command(&mut s, "travel", &["<", "."]);
    assert_eq!(turn.state.hero, start, "{turn:?}");
}

#[test]
fn the_question_is_apart_from_what_was_said_before_it() {
    let config = CharacterConfig {
        role: RoleId::Samurai,
        ..CharacterConfig::default()
    };
    let session = AgentSession::new_with_character(10, config).unwrap();
    let mut s = Seat::new("g", session);
    let turn = run(&mut s, "fire");
    let question = asked(&turn).to_string();
    assert_eq!(question, "In what direction?");
    assert!(!turn.messages.is_empty(), "{turn:?}");
    let before = turn.messages.clone();
    let turn = answer(&mut s, "east");
    for line in before {
        assert!(!turn.messages.contains(&line), "{line} twice: {turn:?}");
    }
}

#[test]
fn a_menu_has_no_empty_row() {
    let mut s = seat("");
    for name in ["help", "options", "optionsfull"] {
        let turn = run(&mut s, name);
        let ask = turn.ask.clone().expect(name);
        let empty = |c: &nethacked_mcp::Choice| c.key.is_none() && c.text.is_empty();
        assert!(!ask.choices.iter().any(empty), "{name}: {ask:?}");
        s.answer(&[None]);
    }
}

#[test]
fn the_status_names_its_attributes_and_the_state_what_is_here() {
    let mut s = seat(r#"{"items":[{"name":"dagger"}]}"#);
    let dagger = letter(&s, "a +0 dagger");
    let turn = command(&mut s, "drop", &[&dagger]);
    let state = serde_json::to_value(&turn.state).unwrap();
    for name in ["St", "Dx", "Co", "In", "Wi", "Ch"] {
        assert!(state["status"]["attrs"][name].is_string(), "{state}");
    }
    assert!(turn.state.here.join(" ").contains("dagger"), "{turn:?}");
    assert_eq!(run(&mut s, "search").state.turn, turn.state.turn + 1);
}

#[test]
fn a_movement_tells_how_far_it_went() {
    let mut s = seat("");
    let mut walked = false;
    let mut blocked = false;
    for _ in 0..20 {
        let turn = run(&mut s, "west");
        let moved = turn.moved.expect("a move");
        walked |= moved.squares == 1 && moved.turns == 1;
        blocked |= moved.squares == 0;
        if blocked {
            break;
        }
    }
    assert!(walked && blocked);
    assert!(run(&mut s, "search").moved.is_none());
    let turn = command(&mut s, "travel", &["1,0"]);
    let moved = turn.moved.expect("a journey");
    assert_eq!(moved.short_of.as_deref(), Some("1,0"));
}

#[test]
fn a_line_that_has_a_square_carries_it() {
    let mut s = seat(r#"{"terrain":[{"kind":"bear_trap","dx":1,"dy":0}]}"#);
    let hero = s.observe().state.hero;
    let found = (0..200)
        .map(|_| run(&mut s, "search"))
        .find(|turn| said(turn).contains("You find a bear trap."))
        .expect("found");
    let placed = &found.at[0];
    assert_eq!((placed.x, placed.y), (hero.x + 1, hero.y), "{found:?}");
    assert!(found.messages.contains(&placed.message));
}

#[test]
fn lookaround_leaves_the_recall_of_messages_alone() {
    let mut s = seat("");
    command(&mut s, "pray", &["y"]);
    let recalled = s.messages();
    let turn = run(&mut s, "lookaround");
    assert!(!turn.messages.is_empty(), "{turn:?}");
    assert_eq!(s.messages(), recalled);
}

#[test]
fn a_thing_has_its_exact_name() {
    let mut s = seat(r#"{"terrain":[{"kind":"locked_door","dx":-2,"dy":0}]}"#);
    let turn = run(&mut s, "search");
    let things = &turn.state.things;
    assert!(
        things.iter().any(|t| t.what.ends_with("door")),
        "{things:?}"
    );
    for thing in things {
        assert!(!thing.what.contains(" or "), "{thing:?}");
    }
}
