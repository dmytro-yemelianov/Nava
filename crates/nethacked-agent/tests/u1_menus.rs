//! U1: the colours and symbols of menus.
//!
//! C reference: `windows.c add_menu`, `get_menu_coloring`, `wintty.c
//! process_menu_window`, `invent.c let_to_name`.

use nethacked_agent::{AgentSession, Answer, Command, MenuItem, PromptKind, Reply};
use nethacked_data::roles::CharacterConfig;
use nethacked_types::Locale;

fn pack(options: &[&str]) -> AgentSession {
    let mut s = AgentSession::new_with_character(3, CharacterConfig::default()).unwrap();
    for option in options {
        assert!(s.set_option(option).accepted, "{option}");
    }
    s
}

fn inventory(s: &mut AgentSession) -> Vec<MenuItem> {
    let Reply::Ask(prompt) = s.command(Command::Inventory, &[]) else {
        panic!("no menu");
    };
    let PromptKind::Menu { items, .. } = prompt.kind else {
        panic!("{:?}", prompt.kind);
    };
    items
}

#[test]
fn a_menu_colour_dresses_the_lines_that_match() {
    let mut s = pack(&[]);
    assert!(s.world_mut().add_menu_color("spear=red&inverse").accepted);
    let items = inventory(&mut s);
    let spear = items.iter().find(|i| i.text.contains("spear")).unwrap();
    assert_eq!(spear.style, Some((1, 7)));
    let others = items.iter().filter(|i| !i.text.contains("spear"));
    assert!(others.clone().count() > 2);
    assert!(others.into_iter().all(|i| i.style.is_none()), "{items:?}");
    s.set_option("!menucolors");
    assert!(inventory(&mut s).iter().all(|i| i.style.is_none()));
}

#[test]
fn by_default_entries_have_symbols_only_in_a_menu_without_heads() {
    let mut s = pack(&[]);
    assert!(inventory(&mut s).iter().all(|i| i.symbol.is_none()));
    s.set_option("!sortpack");
    let items = inventory(&mut s);
    assert!(
        items.iter().all(|i| !i.heading && i.symbol.is_some()),
        "{items:?}"
    );
}

#[test]
fn heads_name_their_symbol_and_entries_show_theirs() {
    for locale in [Locale::En, Locale::Uk] {
        let mut s = pack(&["menu_objsyms:3"]);
        s.world_mut().locale = locale;
        let items = inventory(&mut s);
        let weapons = items.iter().find(|i| i.heading).unwrap();
        assert!(weapons.text.ends_with("  (')')"), "{}", weapons.text);
        let spear = &items[1];
        assert_eq!(spear.symbol.map(|(c, _)| c), Some(')'), "{spear:?}");
    }
}

// C: invent.c getobj with force_invmenu: the list opens at once
#[test]
fn force_invmenu_asks_an_item_with_a_menu() {
    let mut s = pack(&["force_invmenu"]);
    let Reply::Ask(prompt) = s.command(Command::Drop, &[]) else {
        panic!("no list");
    };
    let PromptKind::Menu { items, .. } = &prompt.kind else {
        panic!("{prompt:?}");
    };
    assert_eq!(prompt.text, "What do you want to drop?");
    let at = items.iter().position(|i| i.keys == "a").expect("item a");
    let reply = s.command(Command::Drop, &[Answer::Menu(vec![at])]);
    let Reply::Done { messages, .. } = reply else {
        panic!("{reply:?}");
    };
    assert!(messages.concat().contains("You drop"), "{messages:?}");
}

// C: cmd.c yn_function_menu
#[test]
fn query_menu_gives_the_rows_of_a_yes_no_question() {
    let mut s = pack(&["query_menu"]);
    let prompt = nethacked_agent::Prompt {
        id: "question:answer".into(),
        text: "Really?".into(),
        kind: PromptKind::yes_no("ynq", Some('q')),
    };
    let rows = s.yn_menu(&prompt).expect("a menu");
    let said: Vec<_> = rows
        .iter()
        .map(|r| (r.keys.as_str(), r.text.as_str(), r.preselected))
        .collect();
    assert_eq!(
        said,
        [("y", "Yes", false), ("n", "No", false), ("q", "Quit", true)]
    );
    s.set_option("!query_menu");
    assert!(s.yn_menu(&prompt).is_none());
}
