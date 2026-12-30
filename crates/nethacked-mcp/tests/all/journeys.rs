//! How a journey ends, and the windows that the next command leaves.

use nethacked_agent::AgentSession;
use nethacked_data::{CharacterConfig, RoleId};
use nethacked_mcp::{Outcome, Seat, Turn};

use super::support::*;

fn travel(seat: &mut Seat, to: &str) -> Turn {
    seat.command("travel", None, false, &texts(&[to, "."]))
}

/// A square `dx` columns from the hero.
fn beside(seat: &Seat, dx: isize) -> String {
    let hero = seat.observe().state.hero;
    format!("{},{}", hero.x.saturating_add_signed(dx), hero.y)
}

#[test]
fn a_journey_that_leaves_the_level_names_no_square_of_it() {
    let mut s = seat(r#"{"terrain":[{"kind":"hole","dx":-1,"dy":0}]}"#);
    let to = beside(&s, -2);
    let turn = travel(&mut s, &to);
    assert!(
        format!("{:?}", turn.state.status).contains("Dlvl:2"),
        "{turn:?}"
    );
    let moved = turn.moved.expect("a journey");
    assert_eq!((moved.short_of, moved.why), (None, None));
}

#[test]
fn retravel_goes_where_the_engine_has_it_and_nowhere_else() {
    let mut s = seat("");
    let none = run(&mut s, "retravel");
    assert!(
        said(&none).contains("No travel destination set."),
        "{none:?}"
    );
    assert_eq!(none.moved.and_then(|m| m.short_of), None);
    let to = beside(&s, -1);
    travel(&mut s, &to);
    run(&mut s, "east");
    let again = run(&mut s, "retravel");
    // the engine let the square go when she arrived
    assert!(
        said(&again).contains("No travel destination set."),
        "{again:?}"
    );
    assert_eq!(again.moved.and_then(|m| m.short_of), None);
}

#[test]
fn a_repeated_movement_tells_how_far_it_went() {
    let mut s = seat("");
    run(&mut s, "west");
    let turn = run(&mut s, "repeat");
    assert_eq!(turn.moved.expect("a move").squares, 1);
    run(&mut s, "search");
    assert!(run(&mut s, "repeat").moved.is_none());
    let short = travel(&mut s, "1,0").moved.expect("a journey");
    // as C, `^A` of a journey asks for its square again
    assert_eq!(run(&mut s, "repeat").outcome, Outcome::Ask);
    let again = s.answer(&texts(&["1,0", "."])).moved.expect("a journey");
    assert_eq!((again.short_of, again.why), (short.short_of, short.why));
}

#[test]
fn a_journey_that_something_stopped_says_so() {
    let mut s = seat(r#"{"monsters":[{"name":"grid bug","dx":-2,"dy":0}]}"#);
    let to = beside(&s, -3);
    let moved = travel(&mut s, &to).moved.expect("a journey");
    assert_eq!(moved.short_of, Some(to));
    assert_eq!(
        moved.why.as_deref(),
        Some("it stopped with a hostile monster in sight: a grid bug (1 west)")
    );
}

#[test]
fn under_water_the_look_names_what_lies_there() {
    let stage = r#"{"terrain":[{"kind":"water","dx":-1,"dy":0}],
        "items":[{"name":"amulet of magical breathing","worn":"amulet","known":true}]}"#;
    let mut s = seat(stage);
    let into = s.command("west", None, true, &[]);
    assert!(said(&into).contains("You touch bottom."), "{into:?}");
    let empty = run(&mut s, "look");
    assert_eq!(said(&empty), "You see no objects here.");
    let dagger = letter(&s, "dagger");
    s.command("drop", None, false, &texts(&[&dagger]));
    let full = run(&mut s, "look");
    assert!(said(&full).starts_with("You see here"), "{full:?}");
    assert!(
        full.state.here.iter().all(|l| !l.contains("pool")),
        "{full:?}"
    );
    assert!(full.state.here.iter().any(|l| l.contains("dagger")));
}

#[test]
fn a_pile_is_shown_when_the_boots_that_held_her_up_are_off() {
    let mut s = seat(r#"{"items":[{"name":"levitation boots","known":true}]}"#);
    for name in ["dagger", "food ration"] {
        let key = letter(&s, name);
        s.command("drop", None, false, &texts(&[&key]));
    }
    let boots = letter(&s, "boots");
    s.command("wear", None, false, &texts(&[&boots]));
    let off = s.command("takeoff", None, false, &texts(&[&boots]));
    let lines = &off.messages;
    let down = lines.iter().position(|l| l.contains("You float gently"));
    let pile = lines
        .iter()
        .position(|l| l.starts_with("Things that are here:"));
    assert!(down.is_some() && down < pile, "{off:?}");
}

#[test]
fn the_list_of_spells_is_left_for_the_next_command() {
    let config = CharacterConfig {
        role: RoleId::Wizard,
        ..CharacterConfig::default()
    };
    let session = AgentSession::new_with_character(10, config).unwrap();
    let mut s = Seat::new("g", session);
    assert_eq!(asked(&run(&mut s, "showspells")), "Currently known spells");
    let turn = run(&mut s, "search");
    assert_eq!(
        (turn.outcome, turn.turns),
        (Outcome::Done, Some(1)),
        "{turn:?}"
    );
    let question = "Currently known spells (left for this command)";
    assert_eq!(turn.used[0].question, question);
}

#[test]
fn a_window_that_only_shows_is_left_for_the_next_command() {
    let mut s = seat("");
    for window in ["inventory", "seeall"] {
        assert_eq!(run(&mut s, window).outcome, Outcome::Ask);
        let turn = run(&mut s, "search");
        assert_eq!(
            (turn.outcome, turn.turns),
            (Outcome::Done, Some(1)),
            "{turn:?}"
        );
        assert!(turn.ask.is_none());
        assert_eq!(turn.used[0].answer, None);
        assert!(turn.used[0].question.contains("left for this command"));
    }
    assert_eq!(run(&mut s, "drop").outcome, Outcome::Ask);
    let refused = run(&mut s, "search");
    assert_eq!(refused.outcome, Outcome::Refused, "{refused:?}");
    assert!(refused.used.is_empty() && refused.ask.is_some());
}
