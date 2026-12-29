//! `^A` and a count for the commands whose prompts the session asks.

use nethacked_agent::{AgentSession, Answer, Command, PromptKind, Reply};

fn said(reply: Reply) -> Vec<String> {
    match reply {
        Reply::Done { messages, .. } => messages,
        other => panic!("{other:?}"),
    }
}

// C: cmd.c rhack, do_repeat
#[test]
fn a_command_without_a_step_is_repeated_by_the_session() {
    let mut s = AgentSession::new(1).unwrap();
    s.start_clock(0);
    let first = s.command(Command::Showgold, &[]);
    let again = s.command(Command::Repeat, &[]);
    assert_eq!(said(first), said(again));
}

// C: cmd.c rhack: ECMD_CANCEL of getobj leaves nothing to repeat
#[test]
fn an_escaped_prompt_of_the_session_is_not_repeated() {
    let mut s = AgentSession::new(1).unwrap();
    s.start_clock(0);
    said(s.command(Command::Showgold, &[]));
    let Reply::Ask(_) = s.command(Command::Drop, &[]) else {
        panic!("drop asks")
    };
    s.command(Command::Drop, &[Answer::Cancel]);
    let reply = s.command(Command::Repeat, &[]);
    assert_eq!(said(reply), ["There is no command available to repeat."]);
}

// C: allmain.c moveloop_core: a counted command runs again and asks again
#[test]
fn a_counted_command_that_asks_runs_again() {
    let mut s = AgentSession::new(1).unwrap();
    s.start_clock(0);
    s.command(Command::Count(2), &[]);
    let Reply::Ask(prompt) = s.command(Command::Drop, &[]) else {
        panic!("drop asks")
    };
    let PromptKind::Item { all, .. } = &prompt.kind else {
        panic!("{prompt:?}")
    };
    let letter = all.last().unwrap().letter;
    said(s.command(Command::Drop, &[Answer::Item(letter)]));
    let next = s.take_client_again().expect("once more");
    assert_eq!(next, Command::Drop);
    let Reply::Ask(prompt) = s.command(next, &[]) else {
        panic!("asks again")
    };
    let PromptKind::Item { all, .. } = &prompt.kind else {
        panic!("{prompt:?}")
    };
    let letter = all.last().unwrap().letter;
    said(s.command(Command::Drop, &[Answer::Item(letter)]));
    assert_eq!(s.take_client_again(), None, "the count is used up");
}

// C: cmd.c getdir keeps the key typed in the queue of `^A`
#[test]
fn a_repeated_command_has_the_answers_it_had() {
    let mut s = AgentSession::new(1).unwrap();
    s.start_clock(0);
    let Reply::Ask(_) = s.command(Command::Open, &[]) else {
        panic!("open asks the way")
    };
    let first = s.command(Command::Open, &[Answer::Cancel]);
    let again = s.command(Command::Repeat, &[]);
    assert_eq!(format!("{first:?}"), format!("{again:?}"));
}
