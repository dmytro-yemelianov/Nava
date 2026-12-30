//! C reads no command while the armor's delay runs (allmain.c moveloop_core): every command
//! sees the world after it, and no answer waits for it.

use std::sync::mpsc::channel;
use std::time::Duration;

use nethacked_agent::{parse_character, AgentSession, Answer, Command, Reply};
use nethacked_core::Reply as Said;
use nethacked_sim::ActionAst;

/// A Barbarian whose ring mail (delay 5) is coming off.
fn disrobing() -> AgentSession {
    let c = parse_character(1, None, Some("Barbarian"), None, None, None).unwrap();
    let mut s = AgentSession::new_with_character(1, c).unwrap();
    s.step(ActionAst::TakeOff(2)).unwrap();
    assert!(s.world().armor_delay_runs());
    s
}

/// `play` in a thread of its own, so that a loop without an end fails the test.
fn ends(what: &str, play: impl FnOnce() + Send + 'static) {
    let (done, wait) = channel();
    let game = std::thread::spawn(move || {
        play();
        let _ = done.send(());
    });
    match wait.recv_timeout(Duration::from_secs(60)) {
        Ok(()) => {}
        Err(std::sync::mpsc::RecvTimeoutError::Timeout) => panic!("{what} does not end"),
        Err(_) => std::panic::resume_unwind(game.join().unwrap_err()),
    }
}

/// What the frontends do with a command: the replies until it asks or is over.
fn typed(s: &mut AgentSession, mut cmd: Command) -> (Vec<String>, Reply) {
    let mut lines = Vec::new();
    loop {
        match s.command(cmd, &[]) {
            Reply::Done { messages, .. } if s.pending_question().is_some() => {
                lines.extend(messages);
                cmd = Command::Answer;
            }
            Reply::Done {
                messages,
                events,
                observation,
            } => {
                lines.extend(messages.clone());
                match s.take_client_again() {
                    Some(next) => cmd = next,
                    None => {
                        let done = Reply::Done {
                            messages,
                            events,
                            observation,
                        };
                        return (lines, done);
                    }
                }
            }
            other => return (lines, other),
        }
    }
}

const FINISH: &str = "You finish taking off your mail.";

#[test]
fn a_menu_command_waits_for_the_delay_and_its_answer_ends() {
    let commands = [
        Command::ExtendedList,
        Command::Options,
        Command::OptionsFull,
        Command::Help,
        Command::Whatdoes,
        Command::WhatIs,
        Command::Terrain,
    ];
    for cmd in commands {
        for answer in [Answer::Cancel, Answer::Menu(vec![0])] {
            let (cmd, what) = (cmd.clone(), format!("{cmd:?}, {answer:?}"));
            ends(&what.clone(), move || {
                let mut s = disrobing();
                let turn = s.world().scheduler.turn;
                let (lines, reply) = typed(&mut s, cmd);
                assert!(matches!(reply, Reply::Ask(_)), "{what}: {reply:?}");
                assert!(s.world().dressing().is_none(), "{what}");
                assert!(s.world().scheduler.turn > turn, "{what}");
                assert_eq!(lines.iter().filter(|l| *l == FINISH).count(), 1, "{what}");
                let turn = s.world().scheduler.turn;
                s.command(Command::Answer, &[answer]);
                assert_eq!(s.world().scheduler.turn, turn, "{what}");
            });
        }
    }
}

#[test]
fn a_command_of_the_session_sees_the_world_after_the_delay() {
    for cmd in [
        Command::Inventory,
        Command::Discoveries,
        Command::Look,
        Command::Drop,
        Command::Save,
        Command::Quit,
        Command::PrevMsg,
    ] {
        let mut s = disrobing();
        let (lines, reply) = typed(&mut s, cmd.clone());
        assert!(s.world().dressing().is_none(), "{cmd:?}");
        assert!(lines.iter().any(|l| l == FINISH), "{cmd:?}: {lines:?}");
        let told = s.messages().iter().filter(|l| l.contains(FINISH)).count();
        assert_eq!(told, 1, "{cmd:?}");
        if cmd == Command::Inventory {
            let shown = format!("{reply:?}");
            assert!(!shown.contains("being worn"), "{shown}");
        }
    }
}

#[test]
fn a_wait_and_a_digit_do_not_finish_the_delay() {
    let mut s = disrobing();
    s.command(Command::Count(2), &[]);
    assert!(s.world().armor_delay_runs());
    s.escape_key();
    let left = s.world().dressing().unwrap().turns_left;
    s.command(Command::Wait, &[]);
    assert_eq!(s.world().dressing().unwrap().turns_left, left - 1);
}

#[test]
fn an_answer_ends_when_the_question_came_beside_the_step() {
    // the engine alone: the question is opened and answered while the delay runs
    let openers: [fn(&mut nethacked_sim::SimulationWorld); 3] = [
        |w| w.ask_options(&[], false),
        |w| w.ask_options(&[], true),
        |w| w.doextlist(),
    ];
    for (n, open) in openers.into_iter().enumerate() {
        ends(&format!("question {n}"), move || {
            let mut w = disrobing().world().clone();
            open(&mut w);
            let turn = w.scheduler.turn;
            w.step_player_action(ActionAst::Answer(Said::Quit));
            assert!(w.pending_question().is_none());
            assert_eq!(w.scheduler.turn, turn);
            assert!(w.armor_delay_runs());
            w.step_player_action(ActionAst::Search);
            assert!(w.dressing().is_none());
        });
    }
}

#[test]
fn a_step_that_takes_no_time_waits_for_the_delay_too() {
    for action in [ActionAst::Help, ActionAst::WhatIs, ActionAst::Attributes] {
        let mut w = disrobing().world().clone();
        w.step_player_action(action.clone());
        assert!(w.dressing().is_none(), "{action:?}");
    }
}
