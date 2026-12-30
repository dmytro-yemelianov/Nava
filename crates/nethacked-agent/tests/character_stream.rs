//! A character that an API draws for `random` is drawn on the stream its world goes on with
//! (C `options.c` seeds `rn2` once; role.c draws; `newgame` follows).

use nethacked_agent::{choose_new_game, AgentSession, Chooser, ChooserStep, KeptOptions};
use nethacked_data::choice::{CharacterPicks, Pick};
use nethacked_data::ruleset::{Ruleset, RulesetRef};
use nethacked_data::PetType;
use nethacked_types::Locale;
use serde_json::Value;

fn chooser_game(seed: u64, picks: CharacterPicks, keys: &str) -> AgentSession {
    let mut c = Chooser::new(seed, "Hero", PetType::Any, picks, Locale::En);
    let step = keys.chars().fold(c.step(), |_, k| c.key(k));
    assert_eq!(step, ChooserStep::Done);
    let session = c.into_session(Ruleset::vanilla(), RulesetRef::vanilla());
    session.expect("done").expect("a game")
}

/// C's `-@`: all four options random.
fn all_random() -> CharacterPicks {
    CharacterPicks {
        initrole: Pick::Random,
        initrace: Pick::Random,
        initgend: Pick::Random,
        initalign: Pick::Random,
        ..Default::default()
    }
}

/// The game of a `new_game` with the role left to chance.
fn named_game(seed: u64) -> AgentSession {
    let field = |name: &str| (name == "role").then_some("random");
    let choice = choose_new_game(seed, Some("Hero"), field).expect("a character");
    let (start, _) = KeptOptions::default()
        .and(&[], Locale::En)
        .expect("options");
    let (rules, of) = (Ruleset::vanilla(), RulesetRef::vanilla());
    let world = choice.newgame_with_options(rules, of, start);
    AgentSession::new_with_world(world.expect("a world")).expect("a session")
}

/// The first level, the hero and her kit, and the stream where they left it.
fn whole(session: &AgentSession) -> Value {
    serde_json::to_value(session.world()).unwrap()
}

fn who(session: &AgentSession) -> String {
    let w = session.world();
    let align = w.arena.actors[w.player_id].alignment;
    format!(
        "{:?} {:?} {:?} {align:?}",
        w.role_id, w.hero_race, w.arena.actors[w.player_id].sex
    )
}

#[test]
fn named_random_is_the_choosers_game_with_all_random() {
    for seed in 0..6 {
        let (api, keys) = (named_game(seed), chooser_game(seed, all_random(), ""));
        assert!(whole(&api) == whole(&keys), "seed {seed}");
    }
}

/// `a` draws gender before alignment, the options' checks the other way round, so the two
/// give one character for some seeds only; where they do, the game is the same.
#[test]
fn named_random_is_the_game_of_the_answer_a_for_the_same_character() {
    let same = (0..64u64).find_map(|seed| {
        let a = chooser_game(seed, Default::default(), "a");
        let api = named_game(seed);
        (who(&a) == who(&api)).then_some((seed, a, api))
    });
    let (seed, a, api) = same.expect("a seed with one character both ways");
    assert!(whole(&api) == whole(&a), "seed {seed}");
}
