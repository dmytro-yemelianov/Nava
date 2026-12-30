//! `explore` as a command: the comfort rules have it, and under the original's rules its key
//! and its name do what they always did.

use std::sync::Arc;

use nethacked_agent::{
    command_for_key, command_for_name, command_help, default_keymap, AgentSession, Command, Reply,
    EXPLORE_KEY,
};
use nethacked_data::ruleset::{Ruleset, RulesetRef};
use nethacked_data::CharacterConfig;
use nethacked_types::Locale;

fn comfort() -> AgentSession {
    let mut rules = (*Ruleset::vanilla()).clone();
    rules.mechanics.comfort.explore = true;
    let of = RulesetRef {
        id: "comfort".into(),
        version: "1".into(),
        hash: "0123".into(),
    };
    AgentSession::new_with_ruleset(1, CharacterConfig::default(), Arc::new(rules), of).unwrap()
}

#[test]
fn the_original_rules_have_neither_the_key_nor_the_name() {
    let s = AgentSession::new(1).unwrap();
    assert_eq!(command_for_key(EXPLORE_KEY), None);
    assert_eq!(s.command_for_key(EXPLORE_KEY), None);
    assert_eq!(command_for_name("explore"), None);
    assert_eq!(s.command_for_name("explore"), None);
    assert_eq!(s.keymap(), default_keymap());
    assert!(!s.actions().contains(&"explore"));
}

#[test]
fn the_comfort_rules_add_the_key_and_the_name_matched_whole() {
    let s = comfort();
    assert_eq!(s.command_for_key('\''), Some(Command::Explore));
    assert_eq!(s.command_for_name("explore"), Some(Command::Explore));
    assert_eq!(
        s.command_for_name("exploremode"),
        Some(Command::ExploreMode)
    );
    assert_eq!(s.command_for_name("explor"), None);
    assert_eq!(s.command_for_name("#explore"), None);
    assert!(s.keymap().contains(&('\'', Command::Explore)));
    assert!(s.actions().contains(&"explore"));
    let help = |locale| command_help(&Command::Explore, locale);
    assert!(help(Locale::En).contains("explore"));
    assert!(help(Locale::Uk).contains("досліджувати"));
}

#[test]
fn explore_runs_under_the_comfort_rules_and_is_refused_under_the_original() {
    let mut s = comfort();
    let before = (s.world().hero_coord(), s.view().turn());
    let reply = s.command(Command::Explore, &[]);
    assert!(matches!(reply, Reply::Done { .. }), "{reply:?}");
    let after = (s.world().hero_coord(), s.view().turn());
    assert!(
        after != before || !s.messages().is_empty(),
        "nothing happened: {reply:?}"
    );

    let mut s = AgentSession::new(1).unwrap();
    let turn = s.view().turn();
    s.command(Command::Explore, &[]);
    assert_eq!(s.view().turn(), turn);
    assert!(s
        .messages()
        .last()
        .unwrap()
        .contains("no command to explore"));
}
