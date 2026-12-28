//! M8d F1: the questions and menus of 5.0.1 as a player reads them in Ukrainian.

use nethacked_agent::{command_for_name, AgentSession, Answer, Command};
use nethacked_agent::{Prompt, PromptKind, Reply};
use nethacked_types::{Direction, Locale};
use serde_json::{json, Value};

fn staged(stage: Value) -> AgentSession {
    let mut s = AgentSession::new(42).unwrap();
    s.set_dev(true);
    s.stage(&stage.to_string()).unwrap();
    s.set_locale(Locale::Uk).unwrap();
    s
}

/// Over a box with a lock that is open, with an apple and a leash.
fn over_box() -> AgentSession {
    staged(json!({
        "terrain": [{"kind": "box", "unlocked": true}],
        "items": [{"name": "apple"}, {"name": "leash"}],
    }))
}

fn asked(r: Reply) -> Prompt {
    match r {
        Reply::Ask(p) => p,
        other => panic!("no question: {other:?}"),
    }
}

/// The question the engine holds, as a frontend asks for it.
fn next(s: &mut AgentSession) -> Prompt {
    asked(s.command(Command::Answer, &[]))
}

/// The texts of a menu's rows.
fn rows(p: &Prompt) -> Vec<String> {
    match &p.kind {
        PromptKind::Menu { items, .. } => items.iter().map(|row| row.text.clone()).collect(),
        other => panic!("no menu: {other:?}"),
    }
}

/// Picks the row that has `word`.
fn pick(s: &mut AgentSession, p: &Prompt, word: &str) -> Reply {
    let at = rows(p).iter().position(|r| r.contains(word)).expect(word);
    s.command(Command::Answer, &[Answer::Menu(vec![at])])
}

/// The box's menu, with the row that has `word` picked.
fn in_box(s: &mut AgentSession, word: &str) -> Prompt {
    s.command(Command::Loot, &[]);
    let menu = next(s);
    pick(s, &menu, word);
    next(s)
}

// C: pickup.c menu_loot
#[test]
fn what_goes_into_a_box_is_asked_with_its_name_and_can_be_refused() {
    let mut s = over_box();
    let p = in_box(&mut s, "покласти щось");
    let start = "Речі якого виду покласти в це вмістище: велика скриня";
    assert!(p.text.starts_with(start), "{}", p.text);
    s.command(Command::Answer, &[Answer::Cancel]);
    assert!(s.pending_question().is_none());
}

// C: pickup.c use_container (stash_one), invent.c getobj
#[test]
fn what_is_stashed_is_asked_with_the_name_of_the_box() {
    let mut s = over_box();
    let had = s.inventory().len();
    let p = in_box(&mut s, "сховати одну річ");
    let start = "Що ви хочете покласти в це вмістище: велика скриня";
    assert!(p.text.starts_with(start), "{}", p.text);
    assert!(p.text.ends_with(" або ?*]"), "{}", p.text);
    s.command(Command::Answer, &[Answer::Cancel]);
    assert_eq!(s.inventory().len(), had);
    let apple = s
        .inventory()
        .into_iter()
        .find(|i| i.name.contains("яблуко"));
    let apple = apple.unwrap().letter;
    in_box(&mut s, "сховати одну річ");
    s.command(Command::Answer, &[Answer::Item(apple)]);
    assert_eq!(s.inventory().len(), had - 1);
}

// C: pickup.c dotip
#[test]
fn a_box_over_the_stairs_is_tipped_onto_them() {
    for (answer, turns) in [('y', 1), ('n', 0), ('q', 0)] {
        let mut s = over_box();
        let turn = s.world().scheduler.turn;
        s.command(Command::Tip, &[]);
        let p = next(&mut s);
        let start = "Висипати на сходи: велика скриня";
        assert!(p.text.starts_with(start), "{}", p.text);
        assert!(p.text.ends_with('?'), "{}", p.text);
        s.command(Command::Answer, &[Answer::YesNo(answer)]);
        assert_eq!(s.world().scheduler.turn, turn + turns, "{answer}");
    }
}

// C: cmd.c dotherecmdmenu, there_cmd_menu_self
#[test]
fn the_menu_of_her_own_square_offers_what_5_0_1_added() {
    let mut s = staged(json!({"terrain": [{"kind": "fountain"}]}));
    let here = command_for_name("herecmdmenu").unwrap();
    s.command(here.clone(), &[]);
    let p = next(&mut s);
    assert_eq!(p.text, "Що ви хочете зробити?");
    let added = [
        "Помолитися тут",
        "Написати щось тут",
        "Переглянути свої риси",
        "Згадати останні повідомлення",
    ];
    let shown = rows(&p);
    assert!(
        added.iter().all(|row| shown.iter().any(|r| r == row)),
        "{shown:?}"
    );
    let turn = s.world().scheduler.turn;
    s.command(Command::Answer, &[Answer::Cancel]);
    assert!(s.pending_question().is_none());
    assert_eq!(s.world().scheduler.turn, turn);
    // "Access memories" shows the lines she has read, as a page
    s.command(here.clone(), &[]);
    let p = next(&mut s);
    let done = pick(&mut s, &p, "Згадати останні повідомлення");
    assert!(matches!(done, Reply::Done { .. }), "{done:?}");
}

// C: cmd.c there_cmd_menu_next2u, act_on_act
#[test]
fn the_menu_of_a_neighbour_has_move_here() {
    let mut s = staged(json!({}));
    let there = command_for_name("therecmdmenu").unwrap();
    s.command(there, &[]);
    s.command(Command::Answer, &[Answer::Direction(Direction::NorthEast)]);
    let p = next(&mut s);
    let from = s.world().hero_coord();
    pick(&mut s, &p, "Ступити сюди");
    assert_ne!(s.world().hero_coord(), from);
}

// C: iactions.c itemactions
#[test]
fn a_leash_in_the_pack_is_offered_to_a_pet() {
    let mut s = over_box();
    let pack = asked(s.command(Command::Inventory, &[]));
    let at = rows(&pack).iter().position(|r| r.contains("повідець"));
    s.command(Command::Inventory, &[Answer::Menu(vec![at.unwrap()])]);
    let p = next(&mut s);
    let row = "Узяти улюбленця на цей повідець";
    assert!(rows(&p).iter().any(|r| r == row), "{:?}", rows(&p));
}
