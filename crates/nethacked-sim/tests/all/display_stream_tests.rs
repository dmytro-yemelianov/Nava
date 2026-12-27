//! The display's stream (C rnd.c `rn2_on_display_rng`): what a hallucinating
//! hero imagines draws from it, not from the game's, and a replay answers from
//! the trace's `word` records.

use nethacked_data::display_words::BOGUSMONS;
use nethacked_data::{ItemKindId as K, RoleId};
use nethacked_i18n::monnam::display::{Helper, Word};
use nethacked_sim::display::DisplayStream;

use super::map_object_tests::{afar, call_floor, FAR};

fn word(helper: Helper, text: &str) -> (Helper, Word) {
    let text = text.into();
    (helper, Word { text, code: None })
}

#[test]
fn the_display_stream_is_apart_and_saved() {
    let (w, _) = afar(K::RIN_ADORNMENT, 1);
    assert_eq!(w.role_id, Some(RoleId::Valkyrie));
    let game = w.rng.clone();
    let copy = w.display.clone();
    let first: Vec<u32> = (0..8).map(|_| w.display.rn2(1000)).collect();
    assert_eq!(w.rng, game);
    // a clone is a copy, not a second handle
    assert_eq!(first, (0..8).map(|_| copy.rn2(1000)).collect::<Vec<_>>());
    let saved = serde_json::to_string(&w.display).unwrap();
    let loaded: DisplayStream = serde_json::from_str(&saved).unwrap();
    assert_eq!(loaded.rnd(1000), w.display.rnd(1000));
}

/// C dat/bogusmon.txt as makedefs writes it: the default line first, padded
/// to `MD_PAD_BOGONS`.
#[test]
fn bogus_monsters_are_in_makedefs_layout() {
    assert_eq!(BOGUSMONS[0], format!("grue{}", "_".repeat(15)));
    assert!(BOGUSMONS.iter().all(|line| line.len() >= 19));
}

/// C do_name.c namefloorobj: the name she is called is the recorded one, and
/// only `roguename` draws from the game's stream.
#[test]
fn a_replay_answers_the_imagined_name() {
    let (mut w, _) = afar(K::RIN_ADORNMENT, 1);
    w.hero.afflictions.transient.hallucinating = 1000;
    w.display
        .replay_words(vec![word(Helper::NameFloorObj, "Stud")]);
    let said = call_floor(&mut w, FAR);
    assert!(said[0].ends_with("to call you \"Stud.\""), "{said:?}");
    assert_eq!(w.display.word_replay_state(), (None, 0));

    w.display.replay_words(vec![word(Helper::HColor, "plaid")]);
    call_floor(&mut w, FAR);
    let (difference, left) = w.display.word_replay_state();
    let difference = difference.unwrap();
    assert!(difference.contains("namefloorobj") && difference.contains("hcolor"));
    assert_eq!(left, 1);
}

/// Each redraw of the map shows a hallucinating hero other things, the game's
/// stream aside; when it passes she sees the truth.
// C: display.c see_objects
#[test]
fn the_map_is_imagined_anew_at_each_redraw() {
    let (mut w, _) = afar(K::RIN_ADORNMENT, 1);
    w.update_memory();
    assert_eq!(w.imagined_at(FAR), None);
    w.hero.afflictions.transient.hallucinating = 1000;
    let game = w.rng.clone();
    let mut looks = Vec::new();
    for _ in 0..20 {
        w.update_memory();
        assert_eq!(w.imagined_at(FAR), w.imagined_at(FAR));
        looks.push(w.imagined_at(FAR).expect("something else"));
    }
    looks.dedup();
    assert!(looks.len() > 10, "{looks:?}");
    assert_eq!(w.rng, game);
    w.hero.afflictions.transient.hallucinating = 0;
    assert_eq!(w.imagined_at(FAR), None);
}
