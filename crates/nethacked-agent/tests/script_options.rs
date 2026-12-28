//! GR39-10: what the tutorial's script sets holds for that game only.

use nethacked_agent::{AgentSession, Answer, Command, KeptOptions};
use nethacked_sim::CharacterConfig;

/// A new game whose hero answers yes to the tutorial, with `kept` watching it.
fn tutorial(kept: &mut KeptOptions) -> AgentSession {
    let (mut start, _) = kept.new_game(nethacked_types::Locale::En);
    start.asks_tutorial = true;
    let config = CharacterConfig::default();
    let mut s = AgentSession::new_with_options(3, config, start).unwrap();
    s.opening();
    s.start_clock(1_797_336_000);
    kept.watch(s.world());
    s.command(Command::Answer, &[Answer::Menu(vec![0])]);
    assert!(s.world().quit_leaves_tutorial(), "in the tutorial");
    s
}

// C: nhlua.c nhl_parse_config; dat/tut-1.lua
#[test]
fn a_scripts_option_is_not_kept() {
    let mut kept = KeptOptions::default();
    let mut s = tutorial(&mut kept);
    assert!(s.world().options.mention_walls);
    assert!(!kept.note(s.world(), &[]));
    assert_eq!(kept.text(), "");
    // once she sets it herself it is hers
    assert!(s.set_named_option("!mention_walls").accepted);
    assert!(s.set_named_option("mention_walls").accepted);
    assert!(kept.note(s.world(), &[]));
    assert_eq!(kept.text(), "mention_walls\n");
}

/// Her own setting stays where the script sets the same.
#[test]
fn an_option_she_had_stays_kept() {
    let mut kept = KeptOptions::default();
    let mut s = AgentSession::new(3).unwrap();
    kept.watch(s.world());
    s.set_named_option("mention_walls");
    assert!(kept.note(s.world(), &[]));
    let s = tutorial(&mut kept);
    assert!(!kept.note(s.world(), &[]));
    assert_eq!(kept.text(), "mention_walls\n");
}
