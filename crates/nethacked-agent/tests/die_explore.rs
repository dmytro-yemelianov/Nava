//! GR39-9: in the explore mode the game is not over while "Die?" waits, whoever asks.

use nethacked_agent::{AgentSession, Answer, Command, Reply};
use nethacked_core::Direction;
use nethacked_sim::options::{NewGameOptions, PlayMode};
use nethacked_sim::CharacterConfig;

/// An explore game in which she has just zapped herself with a wand of death.
fn dying() -> (AgentSession, bool) {
    let mut start = NewGameOptions::default();
    start.options.playmode = PlayMode::Explore;
    let config = CharacterConfig::default();
    let mut s = AgentSession::new_with_options(3, config, start).unwrap();
    s.set_dev(true);
    s.stage(r#"{"items":[{"name":"wand of death","spe":3}]}"#)
        .unwrap();
    let wand = s.inventory().last().unwrap().letter;
    let zap = [Answer::Item(wand), Answer::Direction(Direction::None)];
    let Reply::Done { observation, .. } = s.command(Command::Zap, &zap) else {
        panic!("the zap is done");
    };
    (s, observation.is_game_over)
}

// C: end.c done
#[test]
fn the_game_is_over_only_after_yes() {
    for (key, over) in [('n', false), ('y', true)] {
        let (mut s, shown_over) = dying();
        assert!(!shown_over, "{key}: \"Die?\" waits");
        assert_eq!(s.pending_question().map(|q| q.text), Some("Die?".into()));
        let done = s.command(Command::Answer, &[Answer::YesNo(key)]);
        let Reply::Done { observation, .. } = done else {
            panic!("{key}: {done:?}");
        };
        assert_eq!(observation.is_game_over, over, "{key}");
    }
}
