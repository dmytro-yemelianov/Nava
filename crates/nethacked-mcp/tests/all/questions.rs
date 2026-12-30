use nethacked_agent::AgentSession;
use nethacked_data::{CharacterConfig, RoleId};
use nethacked_mcp::{AskKind, Outcome, Seat, Turn};

use crate::support::{answer, asked, letter, row, run, said, seat, texts};

#[test]
fn pray_asks_first() {
    let mut s = seat("");
    let turn = run(&mut s, "pray");
    asked(&turn);
    assert_eq!(turn.ask.as_ref().unwrap().kind, AskKind::YesNo);
    assert_eq!(turn.state.turn, 1);
    let turn = answer(&mut s, "n");
    assert!(turn.ask.is_none());
    assert_eq!(turn.state.turn, 1);
}

fn thrower() -> Seat {
    seat(r#"{"items":[{"name":"dagger","qty":3}]}"#)
}

#[test]
fn a_throw_takes_its_item_and_direction_in_one_call() {
    let mut s = thrower();
    let dagger = letter(&s, "3 +0 daggers");
    let turn = s.command("throw", None, false, &texts(&[&dagger, "west"]));
    assert_eq!(turn.outcome, Outcome::Done, "{turn:?}");
    assert!(row(&s, "daggers").text.contains("2 +0 daggers"));
}

#[test]
fn a_throw_is_asked_in_three_calls() {
    let mut s = thrower();
    let dagger = letter(&s, "3 +0 daggers");
    let turn = run(&mut s, "throw");
    let ask = turn.ask.clone().unwrap();
    assert_eq!(ask.kind, AskKind::Item);
    let offered = |c: &nethacked_mcp::Choice| c.key.as_deref() == Some(dagger.as_str());
    assert!(ask.choices.iter().any(offered), "{ask:?}");
    let turn = answer(&mut s, &dagger);
    assert_eq!(turn.ask.as_ref().unwrap().kind, AskKind::Direction);
    let turn = answer(&mut s, "west");
    assert_eq!(turn.outcome, Outcome::Done);
    assert!(row(&s, "daggers").text.contains("2 +0 daggers"));
}

#[test]
fn an_answer_given_ahead_that_does_not_fit_is_asked() {
    let mut s = thrower();
    let dagger = letter(&s, "3 +0 daggers");
    let turn = s.command("throw", None, false, &texts(&[&dagger, "sideways"]));
    assert_eq!(turn.ask.unwrap().kind, AskKind::Direction);
}

#[test]
fn a_direction_that_is_refused_keeps_the_question() {
    let mut s = seat("");
    let turn = run(&mut s, "kick");
    let text = asked(&turn).to_string();
    let turn = answer(&mut s, "sideways");
    assert_eq!(turn.outcome, Outcome::Refused);
    assert!(said(&turn).contains("direction"), "{}", said(&turn));
    assert_eq!(turn.ask.unwrap().text, text);
    let turn = answer(&mut s, "?");
    assert!(!turn.windows.is_empty() && turn.ask.is_some());
    // a key that names no direction is C's to refuse
    let turn = answer(&mut s, "x");
    assert!(turn.ask.is_none());
    let lines = &turn.windows[0].lines;
    assert!(lines[0].contains("Invalid direction"), "{turn:?}");
}

#[test]
fn a_menu_takes_rows_with_counts() {
    let mut s = seat(r#"{"items":[{"name":"dagger","qty":5}]}"#);
    let turn = run(&mut s, "droptype");
    assert_eq!(turn.ask.as_ref().unwrap().kind, AskKind::MenuAny);
    // the classes, then the objects
    let turn = answer(&mut s, "b");
    let ask = turn.ask.clone().expect("the objects");
    let dagger = ask.choices.iter().find(|c| c.text.contains("5 +0 daggers"));
    let key = dagger.unwrap().key.clone().unwrap();
    let turn = answer(&mut s, &format!("{key}:2"));
    assert_eq!(turn.outcome, Outcome::Done, "{turn:?}");
    assert!(row(&s, "daggers").text.contains("3 +0 daggers"));
}

#[test]
fn a_wish_is_a_line_of_text() {
    let mut s = seat(r#"{"items":[{"name":"wand of wishing","spe":3}]}"#);
    let wand = letter(&s, "wand");
    let turn = s.command("zap", None, false, &texts(&[&wand]));
    assert_eq!(turn.ask.as_ref().unwrap().kind, AskKind::Text);
    let turn = run(&mut s, "search");
    assert_eq!(turn.outcome, Outcome::Refused, "the engine waits");
    assert!(turn.ask.is_some());
    let turn = answer(&mut s, "blessed +0 long sword");
    assert!(said(&turn).contains("long sword"), "{turn:?}");
    assert!(turn.ask.is_none());
}

#[test]
fn a_shop_is_paid_by_its_questions() {
    let mut s = seat(
        r#"{"items":[{"name":"gold piece","qty":100}],
            "room":{"shop":{"type":"delicatessen","unpaid":"dagger"}}}"#,
    );
    let mut turn = run(&mut s, "pay");
    let mut heard = said(&turn);
    for _ in 0..4 {
        let Some(ask) = turn.ask.clone() else { break };
        let reply = match ask.kind {
            AskKind::MenuAny => "a",
            _ => "y",
        };
        turn = answer(&mut s, reply);
        heard.push_str(&said(&turn));
    }
    assert!(turn.ask.is_none(), "{turn:?}");
    assert!(heard.contains("bought"), "{heard}");
}

#[test]
fn the_inventory_menu_is_closed_by_null() {
    let mut s = seat("");
    let turn = run(&mut s, "inventory");
    assert_eq!(turn.ask.unwrap().kind, AskKind::Menu);
    let turn = s.answer(&[None]);
    assert_eq!(turn.outcome, Outcome::Done);
}

#[test]
fn an_answer_to_no_question_is_refused() {
    let mut s = seat("");
    assert_eq!(answer(&mut s, "y").outcome, Outcome::Refused);
}

fn wizard() -> Seat {
    let config = CharacterConfig {
        role: RoleId::Wizard,
        ..CharacterConfig::default()
    };
    let mut session = AgentSession::new_with_character(7, config).unwrap();
    session.set_dev(true);
    session.stage(r#"{"items":[{"name":"mirror"}]}"#).unwrap();
    Seat::new("g", session)
}

/// GR46-2: a directed spell and the mirror are asked as directions, answered by name.
#[test]
fn a_spell_and_the_mirror_take_a_direction_by_name() {
    for way in ["north", "self", "down"] {
        let mut s = wizard();
        asked(&run(&mut s, "cast"));
        let turn = answer(&mut s, "a");
        assert_eq!(turn.ask.as_ref().unwrap().kind, AskKind::Direction);
        let turn = answer(&mut s, way);
        assert!(!said(&turn).contains("direction"), "{way}: {turn:?}");

        let mut s = wizard();
        let mirror = letter(&s, "mirror");
        let turn = s.command("apply", None, false, &texts(&[&mirror]));
        assert_eq!(turn.ask.as_ref().unwrap().kind, AskKind::Direction);
        let turn = answer(&mut s, way);
        assert!(!said(&turn).contains("direction"), "{way}: {turn:?}");
    }
}

/// The commands that show a menu, each after its answers given ahead.
const MENUS: [(&str, &[&str]); 7] = [
    ("apply", &["SACK"]),
    ("apply", &["SACK", ":"]),
    ("loot", &["y"]),
    ("?", &[]),
    ("/", &[]),
    ("#", &["?"]),
    ("drop-type", &[]),
];

fn holder() -> Seat {
    seat(r#"{"items":[{"name":"sack"},{"name":"dagger","qty":3},{"name":"food ration"}]}"#)
}

fn menu_of(name: &str, ahead: &[&str]) -> (Seat, Turn) {
    let mut s = holder();
    let sack = letter(&s, "sack");
    let ahead: Vec<&str> = ahead
        .iter()
        .map(|&a| if a == "SACK" { &sack } else { a })
        .collect();
    let turn = s.command(name, None, false, &texts(&ahead));
    (s, turn)
}

/// GR46-4: every key a menu offers is taken, `:` among them.
#[test]
fn every_key_a_menu_offers_is_taken() {
    let mut colons = 0;
    for (name, ahead) in MENUS {
        let (_, turn) = menu_of(name, ahead);
        let Some(ask) = turn.ask else {
            continue;
        };
        if !matches!(ask.kind, AskKind::Menu | AskKind::MenuAny) {
            continue;
        }
        for key in ask.choices.iter().filter_map(|c| c.key.as_deref()) {
            colons += usize::from(key == ":");
            let (mut s, _) = menu_of(name, ahead);
            let turn = answer(&mut s, key);
            assert_ne!(turn.outcome, Outcome::Refused, "{name} {key}: {turn:?}");
        }
    }
    assert!(colons >= 2, "the bag and the search of commands");
}

/// GR46-6: the `m` and the count of `reqmenu` go with the question that is dropped.
#[test]
fn a_dropped_question_takes_the_reqmenu_and_the_count_with_it() {
    let mut s = seat("");
    s.command("reqmenu", Some(12), false, &[]);
    asked(&run(&mut s, "run"));
    s.answer(&[None]);
    assert_eq!(run(&mut s, "search").state.turn, 2);

    s.command("reqmenu", None, false, &[]);
    asked(&run(&mut s, "run"));
    s.answer(&[None]);
    let turn = run(&mut s, "zap");
    assert!(!said(&turn).contains("prefix"), "{turn:?}");
}

/// GR47-2: the count of a command counts, when the question of the last count was dropped.
#[test]
fn the_same_command_takes_a_new_count_after_a_dropped_one() {
    let mut s = seat(r#"{"items":[{"name":"potion of fruit juice","qty":9}]}"#);
    let potion = texts(&[&letter(&s, "potion")]);
    for count in [3, 4] {
        let turn = s.command("quaff", Some(count), false, &potion);
        assert!(asked(&turn).contains("drink"), "{count}: {turn:?}");
        s.answer(&[None]);
    }
}
