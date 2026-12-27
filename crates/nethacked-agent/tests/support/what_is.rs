//! `/` as a player answers it: the row of its menu, what she looks at, and no more.

use nethacked_agent::{AgentSession, Answer, Command, Reply};

/// What `/` says of `looked`, picked with the row `row` of its menu.
pub fn what_is(s: &mut AgentSession, row: usize, looked: Answer) -> Vec<String> {
    s.command(Command::WhatIs, &[]);
    s.command(Command::Answer, &[Answer::Menu(vec![row])]);
    let Reply::Done { messages, .. } = s.command(Command::Answer, &[looked]) else {
        panic!("the question took no answer");
    };
    // "More info?", then the next square
    while s.pending_question().is_some() {
        s.command(Command::Answer, &[Answer::Cancel]);
    }
    messages
}
