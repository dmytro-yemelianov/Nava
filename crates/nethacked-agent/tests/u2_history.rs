//! U2: what `^P` keeps of a question (F240).
//!
//! C reference: `win/tty/topl.c tty_yn_function`, `win/tty/getline.c`.

use nethacked_agent::{yn_key, yn_line, AgentSession, Answer, Command, PromptKind, Reply};

#[test]
fn a_question_is_kept_with_its_answer() {
    let mut s = AgentSession::new(1).unwrap();
    let Reply::Ask(prompt) = s.command(Command::Quit, &[]) else {
        panic!("no question");
    };
    let PromptKind::YesNo { choices, default } = prompt.kind.clone() else {
        panic!("{prompt:?}");
    };
    s.command(Command::Quit, &[Answer::YesNo('n')]);
    let line = format!("{}n", yn_line(&prompt.text, &choices, default));
    assert!(s.messages().contains(&line), "{line:?} {:?}", s.messages());
}

#[test]
fn the_keys_of_a_question_without_a_default() {
    assert_eq!(yn_key("rl", None, '\x1b'), Some(Answer::Cancel));
    assert_eq!(yn_key("rl", None, 'x'), None);
}

// C: pline.c vpline, MSGTYP_STOP: the line waits at --More-- though the page has room
#[test]
fn a_stop_message_type_breaks_the_page_after_its_line() {
    let mut s = AgentSession::new(1).unwrap();
    assert!(s.world_mut().add_message_type("stop \"two\"").accepted);
    let lines = ["one".to_string(), "two".into(), "three".into()];
    let pages = s.pack_shown(&lines, 80);
    assert_eq!(pages, ["one  two --More--", "three"]);
    let pages = s.pack_shown(&lines[..2], 80);
    assert_eq!(pages, ["one  two --More--", ""]);
}

// C: topl.c more, an escape sets WIN_STOP until an urgent line
#[test]
fn an_escape_at_more_drops_the_rest() {
    let s = AgentSession::new(1).unwrap();
    let rest = ["second --More--".to_string(), "third".into()];
    assert!(s.after_escape(&rest).is_empty());
}

// C: questpgr.c com_pager_core, putmsghistory of the legend's synopsis
#[test]
fn the_legends_synopsis_stands_in_the_history() {
    let mut s = AgentSession::new(1).unwrap();
    s.start_clock(0);
    let has = s.messages().iter().any(|m| m.contains("Amulet of Yendor"));
    assert!(has, "{:?}", s.messages());
}
