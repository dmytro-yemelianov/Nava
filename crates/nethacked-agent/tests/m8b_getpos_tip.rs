//! C's tip of the cursor: a window once, then the line of the goal.

use nethacked_agent::{AgentSession, Command, CursorTip, Reply};
use nethacked_types::Locale;

fn travel_prompt(s: &mut AgentSession) -> (String, String) {
    match s.command(Command::Travel, &[]) {
        Reply::Ask(p) => (p.id, p.text),
        other => panic!("{other:?}"),
    }
}

// C: getpos.c getpos; hack.c handle_tip; dat/nhcore.lua show_getpos_tip
#[test]
fn the_first_cursor_of_a_game_shows_the_tip_once() {
    for (locale, first, line) in [
        (
            Locale::En,
            "Tip: Farlooking or selecting a map location",
            "(For instructions type a '?')  Move cursor to the desired destination:",
        ),
        (
            Locale::Uk,
            "Порада: огляд здалеку або вибір місця на карті",
            "(Вказівки: '?')  Наведіть курсор на бажане місце призначення:",
        ),
    ] {
        let mut s = AgentSession::new(42).unwrap();
        s.set_locale(locale).unwrap();
        let (id, text) = travel_prompt(&mut s);
        // the draws of the hero and of the game are not touched
        let before = s.world().clone().rn2(1 << 30);
        let tip: CursorTip = s.cursor_tip(&id, &text).expect("the tip");
        assert_eq!(s.world().clone().rn2(1 << 30), before);
        assert_eq!(tip.window[0], first);
        assert_eq!(tip.window.len(), 8);
        assert_eq!(tip.line, line);
        assert_eq!(s.cursor_tip(&id, &text), None);
    }
}

#[test]
fn tips_off_shows_none_and_an_engine_cursor_names_its_goal() {
    let mut s = AgentSession::new(42).unwrap();
    assert!(s.set_option("!tips").accepted);
    let (id, text) = travel_prompt(&mut s);
    assert_eq!(s.cursor_tip(&id, &text), None);
    assert!(s.set_option("tips").accepted);
    assert!(s.cursor_tip(&id, &text).is_some());

    // `;` asks the engine for the square
    let mut s = AgentSession::new(42).unwrap();
    s.set_locale(Locale::En).unwrap();
    s.command(Command::Glance, &[]);
    let tip = s.cursor_tip("getpos:glance", "Pick an object.").unwrap();
    assert_eq!(
        tip.line,
        "(For instructions type a '?')  Move cursor to a monster, object or location:"
    );
}

#[test]
fn a_jumps_square_is_the_desired_position() {
    use nethacked_data::{CharacterConfig, RoleId};
    let config = CharacterConfig {
        role: RoleId::Knight,
        ..Default::default()
    };
    let mut s = AgentSession::new_with_character(42, config).unwrap();
    s.set_locale(Locale::En).unwrap();
    s.command(Command::Jump, &[]);
    let asked = s.pending_question().expect("where to jump");
    let tip = s.cursor_tip("question:answer", &asked.text).unwrap();
    assert_eq!(
        tip.line,
        "(For instructions type a '?')  Move cursor to the desired position:"
    );
}
