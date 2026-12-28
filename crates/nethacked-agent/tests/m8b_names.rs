//! Every command of the engine by its C key and by its name after `#`, `m` before a
//! named command, and `?` at a direction.

use nethacked_agent::{
    command_for_key, command_for_name, command_help, default_keymap, AgentSession, Answer, Command,
    PromptKind, Reply,
};
use nethacked_i18n::Locale;
use nethacked_types::Direction;

fn session() -> AgentSession {
    AgentSession::new(7).unwrap()
}

// C: cmd.c extcmdlist, reset_commands
#[test]
fn the_rushes_and_the_versions_are_reached_by_key_and_name() {
    let west = Command::RushMove(Direction::West);
    assert_eq!(command_for_name("rushwest"), Some(west.clone()));
    assert_eq!(command_for_key('\x08'), Some(west.clone()));
    let southeast = Command::RushMove(Direction::SouthEast);
    assert_eq!(command_for_key('\x0e'), Some(southeast));
    assert!(default_keymap().contains(&('\x08', west.clone())));
    assert!(command_help(&west, Locale::En).contains("rush west"));
    assert_eq!(command_for_name("version"), Some(Command::Version));
    assert_eq!(command_for_key('\u{f6}'), Some(Command::Version));
    assert_eq!(command_for_name("optionsfull"), Some(Command::OptionsFull));
    assert_eq!(command_for_name("?"), Some(Command::ExtendedList));
}

// C: version.c doextversion; cmd.c doextlist; options.c doset
#[test]
fn the_named_commands_show_their_windows() {
    let mut s = session();
    let Reply::Done { observation, .. } = s.command(Command::Version, &[]) else {
        panic!("no version");
    };
    assert_eq!(observation.pages.len(), 1);
    s.command(Command::ExtendedList, &[]);
    assert!(s.pending_question().is_some());
    s.command(Command::Answer, &[nethacked_agent::Answer::Cancel]);
    s.command(Command::OptionsFull, &[]);
    assert!(s.pending_question().is_some());
}

// C: cmd.c doextcmd
#[test]
fn a_named_command_that_takes_no_m_runs_and_says_so() {
    let mut s = session();
    s.command(Command::Reqmenu, &[]);
    let line = s.typed_by_name(&Command::Pray).unwrap();
    assert!(line.contains("prefix has no effect"), "{line}");
    let reply = s.command(Command::Pray, &[]);
    assert!(!matches!(reply, Reply::Refused { .. }), "{reply:?}");
    assert_eq!(s.typed_by_name(&Command::Pray), None);
}

// C: cmd.c getdir
#[test]
fn a_question_of_a_direction_is_asked_again_after_its_help() {
    let mut s = session();
    let help = s.direction_help();
    assert!(help.iter().any(|l| l.contains("h- . -l")), "{help:?}");
    let asked = s.command(Command::Kick, &[Answer::Text("?".into())]);
    let Reply::Ask(prompt) = asked else {
        panic!("{asked:?}");
    };
    assert_eq!(prompt.kind, PromptKind::Direction);
}

fn prompt_of(reply: Reply) -> nethacked_agent::Prompt {
    match reply {
        Reply::Ask(prompt) => prompt,
        reply => panic!("no question: {reply:?}"),
    }
}

// C: iactions.c itemactions (PICK_ONE); save.c dosave0
#[test]
fn an_objects_menu_takes_one_key_and_its_question_survives_a_save() {
    let mut s = session();
    s.command(Command::Itemmenu(0), &[]);
    let menu = prompt_of(s.command(Command::Answer, &[]));
    let PromptKind::Menu { items, mode } = &menu.kind else {
        panic!("{menu:?}");
    };
    assert_eq!(*mode, nethacked_agent::MenuMode::One);
    let rows: Vec<_> = items.iter().filter(|i| !i.heading).collect();
    let row = rows.iter().position(|i| i.keys.starts_with('t')).unwrap();
    s.command(Command::Answer, &[Answer::Menu(vec![row])]);
    let asked = prompt_of(s.command(Command::Answer, &[]));
    let (mut loaded, _) = AgentSession::restore(&s.save_bytes()).unwrap();
    assert_eq!(prompt_of(loaded.command(Command::Answer, &[])), asked);
}

// C: cmd.c dotherecmdmenu, getdir
#[test]
fn therecmdmenu_asks_for_one_key_as_getdir_does() {
    let mut s = session();
    s.command(Command::Therecmdmenu, &[]);
    let asked = prompt_of(s.command(Command::Answer, &[]));
    assert_eq!(asked.kind, PromptKind::Direction);
    assert_eq!(asked.id, "getdir:therecmdmenu");
    s.command(Command::Answer, &[Answer::Direction(Direction::West)]);
    // the direction was taken: what is asked now, if anything, is the square's menu
    let q = s.pending_question();
    assert!(q.is_none_or(|q| q.text != asked.text));
}
