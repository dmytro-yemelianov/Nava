//! The commands of M8b by their API names, the `m` prefix and their questions.

use nethacked_agent::{parse_action, ActionArgs, AgentSession, Answer, Command, Reply};
use nethacked_sim::ActionAst;

#[test]
fn the_new_commands_have_their_c_names_and_m_prefixes_the_next_one() {
    let args = ActionArgs::default();
    assert_eq!(parse_action("options", &args), Ok(ActionAst::Options));
    assert_eq!(
        parse_action("m_pickup", &args),
        Ok(ActionAst::Request(Box::new(ActionAst::PickUp)))
    );
    let mut s = AgentSession::new(42).unwrap();
    // the prefix passes no time and holds for one command
    assert!(matches!(
        s.command(Command::Reqmenu, &[]),
        Reply::Done { .. }
    ));
    assert!(matches!(
        s.command(Command::Options, &[]),
        Reply::Done { .. }
    ));
    let menu = s.pending_question().expect("the options menu");
    assert!(menu.rows.iter().any(|r| r.text.starts_with("autopickup [")));
    let done = s.command(Command::Answer, &[Answer::Cancel]);
    assert!(matches!(done, Reply::Done { .. }), "{done:?}");
    assert!(s.pending_question().is_none());
}
