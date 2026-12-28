//! GR39-17 and GR39-18: a running game's bones follow the host's, by ruleset.

use nethacked_agent::AgentSession;

// C: bones.c getbones
#[test]
fn a_file_another_game_took_is_taken_back_without_a_change() {
    let mut s = AgentSession::new(3).unwrap();
    s.sync_bones("D0.3", Some("head\nbody"));
    assert_eq!(s.world().bones_file("D0.3"), Some("head\nbody"));
    s.sync_bones("D0.3", Some("other\nbody"));
    assert_eq!(s.world().bones_file("D0.3"), Some("other\nbody"));
    s.sync_bones("D0.3", None);
    assert_eq!(s.world().bones_file("D0.3"), None);
    assert!(s.held_bones().is_empty() && s.bones_changes().is_empty());
}

#[test]
fn a_rulesets_bones_have_a_plain_name() {
    let s = AgentSession::new(3).unwrap();
    assert_eq!(s.bones_ruleset(), "vanilla-vanilla");
}
