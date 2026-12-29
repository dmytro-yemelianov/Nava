//! The repairs of gate 1's review, by the terminal's keys.

use crate::app::{shows_prevmsg, App};
use crate::input::typed;
use crate::keys::LocalKey;
use crate::more::show_step;
use crate::pad::direction_step;
use crate::prompts::{answer_for_key, PromptStep};
use crate::standing::check_room;
use crate::top::{top_key, TopKey};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use nethacked_agent::{Answer, Command, Prompt, PromptKind, Reply};

fn app(options: &[&str]) -> App {
    let mut app = App {
        session: crate::flow_tests::session(nethacked_types::Locale::En, "{}"),
        seed: 47,
        message: String::new(),
        save_file: Default::default(),
        done: false,
        farewell: None,
        keeper: Default::default(),
        clip: Default::default(),
    };
    for option in options {
        assert!(app.session.set_option(option).accepted, "{option}");
    }
    app
}

fn press(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

/// A key at the top level, its command run as `handle_key` does; the lines said.
fn top(app: &mut App, c: char) -> Vec<String> {
    let reply = match top_key(app, press(KeyCode::Char(c))) {
        TopKey::Run(cmd) => app.session.command(cmd, &[]),
        TopKey::Said(reply) => *reply,
        TopKey::Nothing => return Vec::new(),
        other => panic!("{other:?}"),
    };
    match reply {
        Reply::Done { messages, .. } => messages,
        Reply::Refused { message } => vec![message],
        other => panic!("{other:?}"),
    }
}

fn turn(app: &App) -> u64 {
    app.session.get_observation().turn
}

/// The turns a search takes after `keys`.
fn searched(app: &mut App, keys: &[KeyCode]) -> u64 {
    for &code in keys {
        match top_key(app, press(code)) {
            TopKey::Run(cmd) => drop(app.session.command(cmd, &[])),
            TopKey::Nothing => {}
            other => panic!("{other:?}"),
        }
    }
    let before = turn(app);
    top(app, 's');
    turn(app) - before
}

// GR42-2. C: cmd.c parse, rhack at Escape
#[test]
fn escape_drops_the_count_the_prefix_and_the_repeat() {
    let mut a = app(&[]);
    assert_eq!(searched(&mut a, &[KeyCode::Char('2'), KeyCode::Esc]), 1);
    a.message = "a line".into();
    top_key(&mut a, press(KeyCode::Esc));
    assert_eq!(a.message, "");
    let before = turn(&a);
    top(&mut a, '\x01');
    assert_eq!(turn(&a), before, "nothing to repeat");

    let mut a = app(&["number_pad:1"]);
    top(&mut a, 'n');
    top_key(&mut a, press(KeyCode::Esc));
    let walk = top_key(&mut a, press(KeyCode::Char('4')));
    assert!(matches!(walk, TopKey::Run(Command::Move(_))), "{walk:?}");
}

// GR42-8. C: cmd.c rhack at a bad command
#[test]
fn an_unbound_key_is_told_and_drops_the_count_and_the_repeat() {
    let mut a = app(&["number_pad:1"]);
    top(&mut a, 's');
    top(&mut a, 'n');
    top(&mut a, '2');
    assert_eq!(top(&mut a, 'y'), ["Unknown command 'y'."]);
    let before = turn(&a);
    top(&mut a, '\x01');
    assert_eq!(turn(&a), before, "nothing to repeat");
    assert_eq!(searched(&mut a, &[]), 1, "the count is gone");
    // the terminal's own keys are no unknown ones
    let own = top_key(&mut a, press(KeyCode::Char('{')));
    assert!(matches!(own, TopKey::Local(LocalKey::Language)), "{own:?}");
}

// GR42-7. C: cmd.c rhack records doprev_message
#[test]
fn the_repeat_of_the_previous_message_shows_it_again() {
    let mut a = app(&[]);
    top(&mut a, 's');
    assert!(!shows_prevmsg(&mut a, &Command::Repeat));
    assert!(shows_prevmsg(&mut a, &Command::PrevMsg));
    assert!(shows_prevmsg(&mut a, &Command::Repeat));
}

// GR42-3. C: wintty.c tty_nhgetch clears WIN_STOP on every key
#[test]
fn an_escape_before_a_window_drops_no_line_said_after_it() {
    let mut a = app(&[]);
    let mut observation = a.session.get_observation();
    observation.pages = vec![vec!["a window".into()]];
    observation.page_after = vec![1];
    let lines = ["You probe.".to_string(), "The jackal bites!".to_string()];
    // the escape at --More--, then the key that closes the window
    typed::keys(&[KeyCode::Esc, KeyCode::Char(' ')]);
    show_step(&mut Vec::new(), &mut a, &lines, &observation).unwrap();
    assert_eq!(typed::left(), 0);
    assert_eq!(a.message, "The jackal bites!");
}

// GR42-4. C: wintty.c ttyinv_create_window, two plines
#[test]
fn a_refused_inventory_window_waits_for_the_line_still_unread() {
    let mut a = app(&["perm_invent", "perminv_mode:all"]);
    a.message = "Hello, the last greeting.".into();
    typed::keys(&[KeyCode::Char(' '); 4]);
    let mut out = Vec::new();
    check_room(&mut out, &mut a, (80, 24)).unwrap();
    let drawn = String::from_utf8_lossy(&out);
    assert!(drawn.contains("last greeting. --More--"), "{drawn}");
    assert!(typed::left() < 4, "a key is read at it");
    while typed::next().is_some() {}
}

// GR42-9. C: cmd.c getdir
#[test]
fn a_letter_at_a_direction_is_told_by_itself_under_number_pad() {
    let mut a = app(&["number_pad:1"]);
    let prompt = Prompt {
        id: "getdir:kick".into(),
        text: "In what direction?".into(),
        kind: PromptKind::Direction,
    };
    let mut at = |c| direction_step(&mut a, &prompt, press(KeyCode::Char(c)));
    for c in ['y', 'h', 'j'] {
        let told = PromptStep::Answer(Answer::Text(c.into()));
        assert_eq!(at(c), Some(told), "{c}");
    }
    let west = PromptStep::Answer(Answer::Direction(nethacked_types::Direction::West));
    assert_eq!(at('4'), Some(west));
    assert_eq!(at(' '), Some(PromptStep::Answer(Answer::Cancel)));
}

// GR42-10. C: invent.c getobj (quitchars)
#[test]
fn space_and_enter_leave_the_question_for_an_object() {
    let kind = PromptKind::Item {
        verb: "drop".into(),
        candidates: Vec::new(),
        all: Vec::new(),
    };
    for code in [KeyCode::Char(' '), KeyCode::Enter] {
        let step = answer_for_key(&kind, press(code));
        assert_eq!(step, PromptStep::Answer(Answer::Cancel), "{code:?}");
    }
}

/// The turns a search takes after `count` is typed and `erase` pressed.
fn after_erasing(options: &[&str], count: &str, erase: &[KeyCode]) -> u64 {
    let mut a = app(options);
    for c in count.chars() {
        top(&mut a, c);
    }
    for &code in erase {
        match top_key(&mut a, press(code)) {
            TopKey::Said(reply) => assert!(matches!(*reply, Reply::Refused { .. }), "{reply:?}"),
            other => panic!("{other:?}"),
        }
    }
    searched(&mut a, &[])
}

// F251. C: cmd.c get_count
#[test]
fn backspace_and_delete_shorten_a_count() {
    for code in [KeyCode::Backspace, KeyCode::Delete] {
        assert_eq!(after_erasing(&[], "32", &[code]), 3, "{code:?}");
        assert_eq!(after_erasing(&[], "3", &[code]), 1);
        assert_eq!(after_erasing(&["number_pad:1"], "n32", &[code]), 3);
    }
    let mut a = app(&[]);
    top(&mut a, '2');
    let TopKey::Said(reply) = top_key(&mut a, press(KeyCode::Backspace)) else {
        panic!("not erased");
    };
    let Reply::Refused { message } = *reply else {
        panic!("{reply:?}");
    };
    assert_eq!(message, "Count: ");
}

// F251. C: cmd.c reset_commands (`^J` rushes south, DEL is #terrain), get_count
#[test]
fn enter_and_backspace_do_what_c_binds_to_them() {
    let run = |options: &[&str], keys: &str, code| {
        let mut a = app(options);
        for c in keys.chars() {
            top(&mut a, c);
        }
        top_key(&mut a, press(code))
    };
    let rush = run(&[], "", KeyCode::Enter);
    let south = nethacked_types::Direction::South;
    assert!(
        matches!(rush, TopKey::Run(Command::RushMove(d)) if d == south),
        "{rush:?}"
    );
    for keys in ["", "n"] {
        let options: &[&str] = if keys.is_empty() {
            &[]
        } else {
            &["number_pad:1"]
        };
        let terrain = run(options, keys, KeyCode::Backspace);
        assert!(
            matches!(terrain, TopKey::Run(Command::Terrain)),
            "{terrain:?}"
        );
    }
    let TopKey::Said(reply) = run(&["number_pad:1"], "", KeyCode::Enter) else {
        panic!("bound");
    };
    let Reply::Done { messages, .. } = *reply else {
        panic!("{reply:?}");
    };
    assert_eq!(messages, ["Unknown command '^J'."]);
    assert!(matches!(run(&[], "", KeyCode::Delete), TopKey::Nothing));
}

// GR43-1: the terminal gives the cursor the key as typed, and says which is one
#[test]
fn the_cursor_reads_a_typed_letter_and_an_arrow_under_number_pad() {
    let mut a = app(&["number_pad:1", "!tips"]);
    a.session.world_mut().options.getpos.moveskip = false;
    let glance = nethacked_agent::command_for_name("glance").unwrap();
    let Reply::Ask(prompt) = a.session.command(glance, &[]) else {
        panic!("a square is asked")
    };
    let x = a.session.world().hero_coord().x;
    // C reads `h` and `y` raw: no way; `6` and the arrow move one square each
    let keys = "hy6".chars().map(KeyCode::Char);
    let keys: Vec<_> = keys.chain([KeyCode::Right, KeyCode::Char('.')]).collect();
    typed::keys(&keys);
    let mut stdout = std::io::stdout();
    let answer = crate::cursor::ask_position(&mut stdout, &mut a, &prompt).unwrap();
    let Answer::Position(at) = answer else {
        panic!("{answer:?}")
    };
    assert_eq!((at.x, typed::left()), (x + 2, 0));
}

// GR43-12. C: cmd.c parse, the count of `n` lives inside one call
#[test]
fn an_arrow_ends_the_count_that_n_began() {
    let n = KeyCode::Char('n');
    let [two, zero, four, six] = ['2', '0', '4', '6'].map(KeyCode::Char);
    let mut a = app(&["number_pad:1"]);
    let keys = [n, two, zero, KeyCode::Left, four, six];
    assert_eq!(searched(&mut a, &keys), 1);
    let mut a = app(&["number_pad:1"]);
    assert_eq!(searched(&mut a, &[n, KeyCode::Left, four]), 1);
}

// GR43-14. C: cmd.c getdir, any key bound to a walk, a run or a rush
#[test]
fn run_keys_and_enter_name_a_way_at_a_direction() {
    let way = |options: &[&str], key: KeyEvent| {
        let mut a = app(options);
        let prompt = Prompt {
            id: "question:answer".into(),
            text: "In what direction?".into(),
            kind: PromptKind::Direction,
        };
        match direction_step(&mut a, &prompt, key) {
            Some(PromptStep::Answer(answer)) => answer,
            step => panic!("{step:?}"),
        }
    };
    let west = Answer::Direction(nethacked_types::Direction::West);
    let south = Answer::Direction(nethacked_types::Direction::South);
    assert_eq!(way(&[], press(KeyCode::Char('H'))), west);
    assert_eq!(way(&[], press(KeyCode::Enter)), south);
    let alt4 = KeyEvent::new(KeyCode::Char('4'), KeyModifiers::ALT);
    assert_eq!(way(&["number_pad:1"], alt4), west);
    assert_eq!(
        way(&["number_pad:1"], press(KeyCode::Enter)),
        Answer::Cancel
    );
}
