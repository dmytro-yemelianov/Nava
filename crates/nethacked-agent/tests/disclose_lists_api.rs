//! M8a A2: the lists of the end of the game against C's `a2-end-disclose-*`:
//! the questions in their order, the menu of the order and the pages of the
//! vanquished, the genocided and the conducts.

use nethacked_agent::{AgentSession, Answer, Command, PromptKind, Reply};
use nethacked_replay::{self as oracle, Trace, TraceEvent};
use nethacked_sim::{EndHow, Killer};

/// One question of the trace, what it was answered, and what it showed.
#[derive(Debug, Default)]
struct Asked {
    text: String,
    answer: Option<String>,
    shown: Vec<String>,
}

/// The questions after `#quit`'s own, but for the debug mode's.
fn asked(t: &Trace) -> Vec<Asked> {
    let mut asks: Vec<Asked> = Vec::new();
    for e in &t.events {
        match (e, asks.last_mut()) {
            (TraceEvent::Ask(text), _) => asks.push(Asked {
                text: text.clone(),
                ..Asked::default()
            }),
            (TraceEvent::Cmd(c), Some(a)) => a.answer = Some(c.clone()),
            (TraceEvent::Win(line), Some(a)) => a.shown.push(line.clone()),
            _ => {}
        }
    }
    let theirs = |a: &Asked| !["Really quit without saving?", "Dump core?"].contains(&&*a.text);
    asks.into_iter().filter(theirs).collect()
}

/// The answer the trace gave `kind`; a menu left alone was closed without a
/// pick, and a question left alone is where the trace ends.
fn answer(kind: &PromptKind, given: Option<&str>) -> Option<Answer> {
    let PromptKind::Menu { items, .. } = kind else {
        let c = given?.strip_prefix("yn ")?.chars().next()?;
        return Some(Answer::YesNo(c));
    };
    let pick = given.and_then(|g| g.strip_prefix("pick "));
    let row = |keys: &str| items.iter().position(|i| i.keys == keys);
    let picks = pick.map(|keys| row(keys).unwrap()).into_iter().collect();
    Some(Answer::Menu(picks))
}

fn play(name: &str) {
    let t = oracle::load(name);
    let mut w = oracle::world_from_trace(&t);
    w.set_end_waits(true);
    w.end_game(EndHow::Quit, Killer::default());
    let mut s = AgentSession::new_with_world(w).unwrap();
    s.set_end_context(2026, 20261210, Vec::new());
    let mut answers = Vec::new();
    for a in asked(&t) {
        let Reply::Ask(p) = s.command(Command::Disclose, &answers) else {
            panic!("{name}: no question for {a:?}");
        };
        assert_eq!(p.text, a.text, "{name}");
        let Some(given) = answer(&p.kind, a.answer.as_deref()) else {
            break;
        };
        answers.push(given);
        // the end window follows the last question's page
        let quits = a.answer.as_deref() == Some("yn q");
        if a.shown.is_empty() || quits || a.shown[0].starts_with("Farvel") {
            continue;
        }
        let Reply::Ask(p) = s.command(Command::Disclose, &answers) else {
            panic!("{name}: no page for {a:?}");
        };
        let PromptKind::Page { lines } = p.kind else {
            panic!("{name}: {p:?} is no page");
        };
        assert_eq!(lines, a.shown, "{name}");
        answers.push(Answer::Cancel);
    }
}

#[test]
fn the_lists_of_the_end_are_c_s() {
    for how in ["a", "a-esc", "n", "q", "y"] {
        play(&format!("a2-end-disclose-{how}"));
    }
}

/// C leaves a list out when the menu of its order is escaped, and goes on
/// with the next question.
// C: insight.c list_vanquished
#[test]
fn an_escaped_order_leaves_the_list_out() {
    let t = oracle::load("a2-end-disclose-a");
    let mut w = oracle::world_from_trace(&t);
    w.set_end_waits(true);
    w.end_game(EndHow::Quit, Killer::default());
    let mut s = AgentSession::new_with_world(w).unwrap();
    let mut answers = vec![Answer::YesNo('n'), Answer::YesNo('a'), Answer::Cancel];
    let Reply::Ask(p) = s.command(Command::Disclose, &answers) else {
        panic!("no question");
    };
    assert_eq!(p.text, "Do you want a list of species genocided?");
    answers.push(Answer::YesNo('q'));
    let end = s.command(Command::Disclose, &answers);
    assert!(matches!(end, Reply::Ended(_)), "{end:?}");
}

/// The question before the conducts names the achievements once there is one.
// C: end.c disclose
#[test]
fn the_conducts_question_names_the_achievements() {
    let asked = |achieved: bool| {
        let mut w = oracle::world_from_trace(&oracle::load("a2-end-disclose-n"));
        w.progress.history.uachieved.clear();
        if achieved {
            w.record_achievement(nethacked_data::achievements::ACH_MINE as i8);
        }
        w.set_end_waits(true);
        w.end_game(EndHow::Quit, Killer::default());
        let mut s = AgentSession::new_with_world(w).unwrap();
        let mut answers = Vec::new();
        loop {
            let Reply::Ask(p) = s.command(Command::Disclose, &answers) else {
                panic!("no question of the conducts");
            };
            if p.text.contains("conduct") {
                return p.text;
            }
            answers.push(Answer::YesNo('n'));
        }
    };
    assert_eq!(asked(false), "Do you want to see your conduct?");
    let both = "Do you want to see your conduct and achievements?";
    assert_eq!(asked(true), both);
}
