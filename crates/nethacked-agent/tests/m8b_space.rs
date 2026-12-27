//! Space with `rest_on_space` off ends the count and the prefix typed before it.

use nethacked_agent::{AgentSession, Command, Reply};

// C: cmd.c rhack
#[test]
fn space_ends_the_count_and_the_m_prefix() {
    let mut s = AgentSession::new(42).unwrap();
    let turn = s.world().scheduler.turn;
    s.command(Command::Count(2), &[]);
    s.command(Command::Count(0), &[]);
    s.space_key();
    s.command(Command::Search, &[]);
    assert_eq!(s.world().scheduler.turn, turn + 1);

    s.command(Command::Reqmenu, &[]);
    s.space_key();
    let done = s.command(Command::Options, &[]);
    assert!(matches!(done, Reply::Done { .. }), "{done:?}");
    let menu = s.pending_question().expect("the options menu");
    // the simple menu, not `#optionsfull`
    assert!(menu.rows.iter().any(|r| r.text.starts_with("autopickup ")));
}
