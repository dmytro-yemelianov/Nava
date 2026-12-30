//! What a reply tells: the hero's knowledge, and nothing moves when it is read.

use nethacked_mcp::{Seat, Turn};
use nethacked_types::Locale;

use crate::support::{answer, run, save, seat};

fn json(turn: &Turn) -> String {
    serde_json::to_string(turn).unwrap()
}

fn read_all(s: &mut Seat) -> Turn {
    let before = save(s);
    let turn = s.observe();
    for thing in &turn.state.things {
        s.look_at(thing.x, thing.y).unwrap();
    }
    s.look_at(1, 1).unwrap();
    assert_eq!(s.observe(), turn);
    assert_eq!(save(s), before);
    turn
}

#[test]
fn a_reply_holds_the_map_and_names_its_things() {
    let mut s = seat(r#"{"monsters":[{"name":"jackal","dx":-1,"dy":0}]}"#);
    let turn = read_all(&mut s);
    assert_eq!(turn.state.map.len(), 21);
    let hero = turn.state.hero;
    let jackal = turn.state.things.iter().find(|t| t.x == hero.x - 1);
    let jackal = jackal.expect("the jackal");
    assert!(jackal.what.contains("jackal"), "{}", jackal.what);
    assert_eq!(
        turn.state.map[hero.y].chars().nth(jackal.x),
        Some(jackal.ch)
    );
    // the room's floor and walls are no things
    assert!(turn.state.things.len() < 5, "{:?}", turn.state.things);
    assert!(s.look_at(80, 0).is_none());
}

#[test]
fn a_mimic_is_what_it_poses_as() {
    let mut s =
        seat(r#"{"monsters":[{"name":"small mimic","dx":-2,"dy":-1,"disguise":"fountain"}]}"#);
    let turn = read_all(&mut s);
    assert!(!json(&turn).contains("mimic"), "{}", json(&turn));
    assert!(turn.state.things.iter().any(|t| t.ch == '{'));
}

#[test]
fn a_blind_hero_is_told_of_no_monster_she_does_not_sense() {
    let mut s = seat(
        r#"{"intrinsics":[{"prop":"Blinded","timeout":100}],
            "monsters":[{"name":"jackal","dx":-3,"dy":0}]}"#,
    );
    let turn = read_all(&mut s);
    assert!(!json(&turn).contains("jackal"), "{}", json(&turn));
    let hero = turn.state.hero;
    let there = s.look_at(hero.x - 3, hero.y).unwrap();
    assert!(!there.contains("jackal"), "{there}");
}

#[test]
fn a_hallucinating_look_draws_nothing_of_the_game() {
    let mut s = seat(
        r#"{"intrinsics":[{"prop":"Halluc","timeout":100}],
            "monsters":[{"name":"jackal","dx":-1,"dy":0}]}"#,
    );
    read_all(&mut s);
}

#[test]
fn what_she_no_longer_sees_is_marked_remembered() {
    let mut s = seat(r#"{"terrain":[{"kind":"fountain","dx":-3,"dy":0}]}"#);
    let fountain = |turn: &Turn| turn.state.things.iter().find(|t| t.ch == '{').cloned();
    assert!(!fountain(&s.observe()).expect("in sight").remembered);
    let blind = r#"{"intrinsics":[{"prop":"Blinded","timeout":100}]}"#;
    s.session_mut().stage(blind).unwrap();
    let turn = read_all(&mut s);
    assert!(fountain(&turn).expect("remembered").remembered, "{turn:?}");
}

#[test]
fn a_look_leaves_an_open_question() {
    let mut s = seat("");
    run(&mut s, "pray");
    let turn = read_all(&mut s);
    assert!(turn.ask.is_some());
    assert!(answer(&mut s, "n").ask.is_none());
}

#[test]
fn the_game_speaks_ukrainian() {
    let mut s = seat("");
    s.session_mut().set_locale(Locale::Uk).unwrap();
    let cyrillic = |text: &str| text.chars().any(|c| ('а'..='я').contains(&c));
    let turn = run(&mut s, "dance");
    assert!(cyrillic(&turn.messages[0]), "{turn:?}");
    let turn = run(&mut s, "pray");
    assert!(cyrillic(&turn.ask.unwrap().text));
    let things = s.observe().state.things;
    assert!(things.iter().all(|t| cyrillic(&t.what)), "{things:?}");
}
