//! M6A A1: the questions of wave 1 and 2 reach the command API, the text actions
//! and wasm with the engine's text, and take an answer.

#[path = "support/asked.rs"]
mod asked;

use asked::{Asked, CASES};
use nethacked_agent::{
    direction_for_key, ActionArgs, AgentSession, Answer, Command, PromptKind, Reply,
};
use serde_json::json;

/// `case` asked through the command API, answered there.
fn through_the_command_api(case: &Asked) {
    let mut s = case.asked();
    let text = s.pending_question().expect(case.name).text;
    assert!(case.text.is_match(&text), "{}: {text}", case.name);
    let Reply::Ask(p) = s.command(Command::Answer, &[]) else {
        panic!("{}: not asked", case.name);
    };
    assert_eq!(p.text, text, "{}", case.name);
    let answer = match p.kind {
        PromptKind::YesNo { .. } => Answer::YesNo(case.answer.chars().next().unwrap()),
        PromptKind::Text => Answer::Text(case.answer.into()),
        PromptKind::Direction => {
            let key = case.answer.chars().next().unwrap();
            Answer::Direction(direction_for_key(key).expect(case.name))
        }
        other => panic!("{}: {other:?}", case.name),
    };
    let r = s.command(Command::Answer, &[answer]);
    assert!(matches!(r, Reply::Done { .. }), "{}: {r:?}", case.name);
    let next = s.pending_question().map(|q| q.text);
    assert_ne!(next, Some(text), "{}: asked again", case.name);
}

#[test]
fn direction_is_asked_and_answered() {
    through_the_command_api(&CASES[0]);
}

#[test]
fn feature_is_asked_and_answered() {
    through_the_command_api(&CASES[1]);
}

#[test]
fn lock_is_asked_and_answered() {
    through_the_command_api(&CASES[2]);
}

#[test]
fn untrap_is_asked_and_answered() {
    through_the_command_api(&CASES[3]);
}

#[test]
fn trap_is_asked_and_answered() {
    through_the_command_api(&CASES[4]);
}

#[test]
fn teleport_is_asked_and_answered() {
    through_the_command_api(&CASES[5]);
}

#[test]
fn each_question_is_answered_through_the_text_action() {
    for case in &CASES {
        let mut s = case.asked();
        let text = s.pending_question().expect(case.name).text;
        let step = |s: &mut AgentSession, action: &str, arg: &str| {
            let args = ActionArgs {
                text: Some(arg.into()),
                ..Default::default()
            };
            s.step_named(action, &args).expect(case.name)
        };
        let shown = step(&mut s, "wait", "");
        assert_eq!(json!(shown)["question"]["text"], text, "{}", case.name);
        step(&mut s, "answer", case.answer);
        let next = s.pending_question().map(|q| q.text);
        assert_ne!(next, Some(text), "{}: asked again", case.name);
    }
}
