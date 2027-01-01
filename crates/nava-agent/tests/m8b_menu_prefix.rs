//! M8b I2: the menus after `m`, and the menu of an object that a pick in the pack opens.

use nava_agent::{AgentSession, Answer, Command, MenuMode, PromptKind, Reply};

fn told(reply: Reply) -> Vec<String> {
    match reply {
        Reply::Done { messages, .. } => messages,
        other => panic!("not done: {other:?}"),
    }
}

/// The rows of the menu that `cmd` asks with, one of them to pick.
fn rows(s: &mut AgentSession, cmd: Command) -> Vec<String> {
    match s.command(cmd, &[]) {
        Reply::Ask(p) => match p.kind {
            PromptKind::Menu { items, mode } => {
                assert_eq!(mode, MenuMode::One);
                items.into_iter().map(|row| row.text).collect()
            }
            other => panic!("no menu: {other:?}"),
        },
        other => panic!("no question: {other:?}"),
    }
}

/// `cmd` after `m`, the row that has `word` picked.
fn m_pick(s: &mut AgentSession, cmd: Command, word: &str) {
    s.command(Command::Reqmenu, &[]);
    let row = rows(s, cmd.clone());
    let row = row.iter().position(|r| r.contains(word)).expect(word);
    s.command(cmd, &[Answer::Menu(vec![row])]);
}

/// The text of the engine's question, which is then left.
fn asked(s: &mut AgentSession) -> String {
    let text = s.pending_question().expect("a question").text;
    s.command(Command::Answer, &[Answer::Cancel]);
    text
}

fn session() -> AgentSession {
    AgentSession::new(42).unwrap()
}

// C: cmd.c do_reqmenu, rhack
#[test]
fn m_is_cancelled_by_another_and_refused_by_what_does_not_take_it() {
    let mut s = session();
    let turn = s.world().scheduler.turn;
    assert!(told(s.command(Command::Reqmenu, &[])).is_empty());
    let twice = told(s.command(Command::Reqmenu, &[]));
    assert_eq!(twice, ["Double m prefix, canceled."]);
    s.command(Command::Reqmenu, &[]);
    let Reply::Refused { message, .. } = s.command(Command::Read, &[]) else {
        panic!("read runs after m");
    };
    assert_eq!(message, "The read command does not accept 'm' prefix.");
    assert_eq!(s.world().scheduler.turn, turn);
    // the prefix is gone
    assert!(!matches!(
        s.command(Command::SeeAll, &[]),
        Reply::Refused { .. }
    ));
}

// C: invent.c ddoinv, dispinv_with_action, doprwep
#[test]
fn a_pick_in_the_pack_opens_the_menu_of_the_object() {
    let mut s = session();
    let pack = rows(&mut s, Command::Inventory);
    let row = pack
        .iter()
        .position(|r| r.contains("in right hand"))
        .unwrap();
    s.command(Command::Inventory, &[Answer::Menu(vec![row])]);
    let by_pack = asked(&mut s);
    assert!(by_pack.starts_with("Do what with the "), "{by_pack}");
    // one line without the prefix, the menu with it
    assert_eq!(told(s.command(Command::SeeWeapon, &[])).len(), 1);
    m_pick(&mut s, Command::SeeWeapon, "in right hand");
    assert_eq!(asked(&mut s), by_pack);
    // a heading picks nothing
    let none = s.command(Command::Inventory, &[Answer::Menu(vec![0])]);
    assert!(told(none).is_empty());
    assert!(s.pending_question().is_none());
}

// C: invent.c doprgold; dungeon.c dooverview
#[test]
fn m_makes_menus_of_her_gold_and_of_the_levels() {
    let mut s = session();
    s.world_mut().player_gold = 20;
    m_pick(&mut s, Command::Showgold, "20 gold pieces");
    assert!(asked(&mut s).starts_with("Do what with "));
    m_pick(&mut s, Command::Overview, "Level 1");
    assert!(s.pending_question().is_some(), "the level's name");
}

// C: cmd.c dotravel (`iflags.menu_requested`), getpos.c getpos_menu
#[test]
fn travel_after_m_asks_with_a_menu_and_not_with_the_cursor() {
    let mut s = session();
    s.command(Command::Reqmenu, &[]);
    s.command(Command::Travel, &[]);
    let text = asked(&mut s);
    assert!(text.starts_with("Pick an interesting thing"), "{text}");
    let Reply::Ask(cursor) = s.command(Command::Travel, &[]) else {
        panic!("the prefix is gone");
    };
    assert_eq!(cursor.kind, PromptKind::Position);
}

// C: invent.c sortloot, display_pickinv: nothing to compare it with, so it is never classed
#[test]
fn a_lone_thing_in_use_has_no_heading_of_its_own() {
    let mut w = nava_sim::SimulationWorld::new_with_seed(7);
    let wielded = w.uwep().expect("she wields something");
    w.setworn(None, nava_sim::ALL_WORN);
    w.arena.items.retain(|id, _| id == wielded);
    w.set_uwep(Some(wielded));
    let mut s = AgentSession::new_with_world(w).unwrap();
    let shown = rows(&mut s, Command::SeeAll);
    let want = ["Inventory in use", "a +1 spear (weapon in right hand)"];
    assert_eq!(shown, want);
}
