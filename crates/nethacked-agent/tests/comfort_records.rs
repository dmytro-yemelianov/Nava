//! A game under rules of its own keeps its scores apart, and its save keeps its rules.

use std::path::Path;
use std::sync::Arc;

use nethacked_agent::datadir::{record_path, scores_dir};
use nethacked_agent::{scores_ruleset, AgentSession};
use nethacked_data::ruleset::{Ruleset, RulesetRef};
use nethacked_data::CharacterConfig;

fn comfort() -> (Arc<Ruleset>, RulesetRef) {
    let mut rules = (*Ruleset::vanilla()).clone();
    rules.mechanics.comfort.explore = true;
    let of = RulesetRef {
        id: "comfort".into(),
        version: "1".into(),
        hash: "0123".into(),
    };
    (Arc::new(rules), of)
}

#[test]
fn the_originals_scores_stay_where_they_were_and_others_have_their_own() {
    let data = Path::new("data");
    let original = RulesetRef::vanilla();
    assert_eq!(scores_ruleset(&original), None);
    assert_eq!(scores_dir(data, &original), data);
    assert_eq!(
        record_path(&scores_dir(data, &original)),
        data.join("record")
    );

    let (rules, of) = comfort();
    assert_eq!(scores_ruleset(&of).as_deref(), Some("comfort-0123"));
    assert_eq!(scores_dir(data, &of), data.join("scores/comfort-0123"));
    let s = AgentSession::new_with_ruleset(1, CharacterConfig::default(), rules, of).unwrap();
    assert_eq!(s.scores_ruleset(), Some(s.bones_ruleset()));
}

#[test]
fn a_saved_comfort_game_goes_on_with_its_rules() {
    let (rules, of) = comfort();
    let first = AgentSession::new_with_ruleset(1, CharacterConfig::default(), rules.clone(), of);
    let bytes = first.unwrap().save_bytes();
    let (rules, of) = comfort();
    let (back, _) = AgentSession::restore_with_ruleset(&bytes, rules, &of).unwrap();
    assert!(back.has_explore());
    assert_eq!(back.scores_ruleset().as_deref(), Some("comfort-0123"));
    assert!(AgentSession::restore(&bytes).is_err());
}
