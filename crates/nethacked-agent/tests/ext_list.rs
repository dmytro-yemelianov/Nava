//! `#?`, the menu of the extended commands.

use nethacked_agent::{command_for_name, AgentSession, Answer, Command, MenuItem};
use nethacked_agent::{PromptKind, Reply};
use nethacked_types::Locale;

/// The rows of the pending menu.
fn menu(s: &mut AgentSession) -> Vec<MenuItem> {
    let Reply::Ask(prompt) = s.command(Command::Answer, &[]) else {
        panic!("no menu");
    };
    let PromptKind::Menu { items, .. } = prompt.kind else {
        panic!("not a menu");
    };
    items
}

fn pick(s: &mut AgentSession, items: &[MenuItem], key: char) {
    let choices: Vec<_> = items.iter().filter(|i| !i.keys.is_empty()).collect();
    assert_eq!(choices.len(), 2, "{items:?}");
    let row = items.iter().position(|i| i.keys.starts_with(key)).unwrap();
    s.command(Command::Answer, &[Answer::Menu(vec![row])]);
}

/// The names of the commands listed.
fn names(items: &[MenuItem]) -> Vec<String> {
    let lines = items.iter().filter(|i| i.text.starts_with(' '));
    lines
        .filter_map(|i| i.text.split_whitespace().next())
        .map(str::to_string)
        .collect()
}

fn open(locale: Locale) -> AgentSession {
    let mut s = AgentSession::new(42).unwrap();
    s.world_mut().locale = locale;
    s.command(Command::ExtendedList, &[]);
    s
}

// C: cmd.c doextlist, doc_extcmd_flagstr
#[test]
fn the_list_marks_its_commands_and_leaves_out_those_that_do_not_complete() {
    let mut s = open(Locale::En);
    let all = menu(&mut s);
    assert_eq!(all[0].text, "Extended Commands List");
    let line = |name: &str| {
        let start = format!(" {name:<14} ");
        let found = all.iter().find(|i| i.text.starts_with(&start));
        found.expect(name).text.clone()
    };
    assert!(line("chat").contains("[A]"), "{}", line("chat"));
    assert!(line("apply").contains(" [m] "), "{}", line("apply"));
    // every line is one that can be typed; `#` is the frontends' own line
    for name in names(&all).iter().filter(|n| *n != "#") {
        assert!(command_for_name(name).is_some(), "{name}");
    }
    assert!(all
        .iter()
        .any(|i| i.heading && i.text == "Extended commands"));

    pick(&mut s, &all, 'a');
    let auto = menu(&mut s);
    assert!(names(&auto).len() < names(&all).len());
    assert!(!names(&auto).contains(&"apply".into()));
    assert!(auto
        .iter()
        .any(|i| i.text.starts_with("Switch to including")));
}

// C: cmd.c doextlist (`getlin`, `strstri`, `pmatchi`)
#[test]
fn a_search_shows_what_matches_and_turns_back() {
    let mut s = open(Locale::En);
    let all = menu(&mut s);
    pick(&mut s, &all, ':');
    s.command(Command::Answer, &[Answer::Text("  PRAY ".into())]);
    let found = menu(&mut s);
    assert!(names(&found).contains(&"pray".into()));
    assert!(names(&found).len() < 4, "{found:?}");
    assert!(found
        .iter()
        .any(|i| i.text == "Switch back from search (\"PRAY\")"));
    pick(&mut s, &found, 's');
    assert_eq!(names(&menu(&mut s)), names(&all));

    pick(&mut s, &all, ':');
    s.command(Command::Answer, &[Answer::Text("p?ay".into())]);
    // `pmatchi` takes the whole of the name
    let wild = menu(&mut s);
    assert_eq!(names(&wild), ["pray"]);
    pick(&mut s, &wild, 's');
    let all = menu(&mut s);
    pick(&mut s, &all, ':');
    s.command(Command::Answer, &[Answer::Text("zzzz".into())]);
    assert!(menu(&mut s).iter().any(|i| i.text == "no matches"));
}

// C: cmd.c doextlist (an empty phrase shows nothing again)
#[test]
fn an_empty_phrase_closes_the_list() {
    let mut s = open(Locale::Uk);
    let all = menu(&mut s);
    assert_eq!(all[0].text, "Перелік розширених команд");
    pick(&mut s, &all, ':');
    s.command(Command::Answer, &[Answer::Text(String::new())]);
    assert!(s.pending_question().is_none());
}
