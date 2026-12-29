//! The end of a game in the terminal: the questions and pages of a death, a
//! quit and an escape in C's order, in both languages, and Escape.

use crate::app::App;
use crate::endgame::end_questions;
use crate::prompts::{answer_for_key, PromptStep};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use nethacked_agent::{AgentSession, Answer, Command, PromptKind, Reply};
use nethacked_i18n::{Locale, Messages};

/// What was shown: a question's words, or a page.
#[derive(Debug)]
enum Shown {
    Question(String),
    Page,
}

fn key(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

fn session(seed: u64, locale: Locale) -> AgentSession {
    let mut s = AgentSession::new(seed).unwrap();
    s.set_dev(true);
    s.set_locale(locale).unwrap();
    s
}

/// `command`, and `y` to the question it asks.
fn yes(s: &mut AgentSession, command: Command) {
    // the engine's own question waits for `answer`, a command's for the command
    let again = match s.command(command.clone(), &[]) {
        Reply::Ask(_) => command,
        Reply::Done { .. } => Command::Answer,
        reply => panic!("{command:?} asks: {reply:?}"),
    };
    let done = s.command(again, &[Answer::YesNo('y')]);
    assert!(s.world().game_end().is_some(), "{done:?}");
}

/// Her death by her own wand of death.
fn dead(locale: Locale) -> AgentSession {
    let mut s = session(3, locale);
    s.stage(r#"{"items":[{"name":"wand of death","spe":3}]}"#)
        .unwrap();
    let wand = s.inventory().last().unwrap().letter;
    let PromptStep::Answer(herself) =
        answer_for_key(&PromptKind::Direction, key(KeyCode::Char('.')))
    else {
        panic!("'.' is a direction");
    };
    let done = s.command(Command::Zap, &[Answer::Item(wand), herself]);
    assert!(s.world().game_end().is_some(), "{done:?}");
    s
}

fn quit(locale: Locale) -> AgentSession {
    let mut s = session(3, locale);
    yes(&mut s, Command::Quit);
    s
}

/// Up the stairs of the first level, without the Amulet.
fn escaped(locale: Locale) -> AgentSession {
    let mut s = session(3, locale);
    yes(&mut s, Command::Up);
    s
}

/// The end of `session`, each question answered by the key `answer`.
fn run(session: AgentSession, name: &str, answer: KeyCode) -> Vec<Shown> {
    let dir = std::env::temp_dir().join(format!("nh-tui-end-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut app = App {
        session,
        seed: 3,
        message: String::new(),
        save_file: dir.join("save/hero.ned"),
        done: false,
        farewell: None,
        keeper: Default::default(),
        clip: Default::default(),
    };
    let mut shown = Vec::new();
    end_questions(&mut app, &dir, |_, prompt| {
        let code = match &prompt.kind {
            PromptKind::Page { .. } => {
                shown.push(Shown::Page);
                KeyCode::Char(' ')
            }
            _ => {
                shown.push(Shown::Question(prompt.text.clone()));
                answer
            }
        };
        match answer_for_key(&prompt.kind, key(code)) {
            PromptStep::Answer(a) => Ok(a),
            step => panic!("{code:?} gave {step:?} at {}", prompt.text),
        }
    })
    .unwrap();
    assert!(app.done);
    let _ = std::fs::remove_dir_all(&dir);
    shown
}

fn questions(shown: &[Shown]) -> Vec<&str> {
    let mut asked = Vec::new();
    for s in shown {
        if let Shown::Question(q) = s {
            asked.push(q.as_str());
        }
    }
    asked
}

/// C `disclose`'s questions, in order, for a hero who killed nothing.
fn asked(loc: Locale) -> [&'static str; 4] {
    [
        Messages::disclose_question('i', loc),
        Messages::disclose_question('a', loc),
        Messages::conduct_question(false, loc),
        Messages::disclose_question('o', loc),
    ]
}

// C: end.c disclose, really_done
#[test]
fn the_end_asks_and_shows_in_cs_order() {
    type Ending = fn(Locale) -> AgentSession;
    let ends: [(&str, Ending); 3] = [("death", dead), ("quit", quit), ("escape", escaped)];
    for loc in [Locale::En, Locale::Uk] {
        for (name, end) in ends {
            let shown = run(end(loc), &format!("{name}-{loc:?}"), KeyCode::Char('y'));
            assert_eq!(questions(&shown), asked(loc), "{name} {loc:?}");
            // a page follows each question, then the end's window
            let pages_after: Vec<bool> = shown
                .windows(2)
                .filter(|w| matches!(w[0], Shown::Question(_)))
                .map(|w| matches!(w[1], Shown::Page))
                .collect();
            assert_eq!(pages_after, [true; 4], "{name} {loc:?} {shown:?}");
            assert!(matches!(shown.last(), Some(Shown::Page)), "{name}");
        }
    }
}

/// C `done_stopprint`: after Escape at a question nothing more is asked and the
/// end's window is not shown.
#[test]
fn escape_stops_the_rest_of_the_end() {
    for loc in [Locale::En, Locale::Uk] {
        for (name, end) in [
            ("death", dead(loc)),
            ("quit", quit(loc)),
            ("escape", escaped(loc)),
        ] {
            let shown = run(end, &format!("esc-{name}-{loc:?}"), KeyCode::Esc);
            assert_eq!(questions(&shown), asked(loc)[..1], "{name} {loc:?}");
            // at most the list of scores
            assert!(shown.len() <= 2, "{name} {loc:?} {shown:?}");
        }
    }
}

// GR39-16: the bones of a step the hang-up broke off are deleted before the save
#[test]
fn a_hang_up_deletes_the_bones_the_game_took() {
    let dir = std::env::temp_dir().join(format!("nh-tui-end-{}-hup-bones", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut session = AgentSession::new(3).unwrap();
    let folder = dir.join("bones").join(session.bones_ruleset());
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("D0.3"), "head\nbody").unwrap();
    std::fs::write(dir.join("options"), "").unwrap();
    let mut keeper = crate::keep::Keeper::load(&dir);
    keeper.attach(&mut session);
    session.world_mut().take_bones("D0.3", &mut Vec::new());
    let mut app = App {
        session,
        seed: 3,
        message: String::new(),
        save_file: dir.join("save/hero.ned"),
        done: false,
        farewell: None,
        keeper,
        clip: Default::default(),
    };
    crate::app::end_after_hangup(&mut app, &dir).unwrap();
    assert!(app.save_file.exists() && !folder.join("D0.3").exists());
    let _ = std::fs::remove_dir_all(&dir);
}
