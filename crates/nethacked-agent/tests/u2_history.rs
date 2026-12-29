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
