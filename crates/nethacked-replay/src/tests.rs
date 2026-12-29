use nethacked_sim::SimulationWorld;

use crate::header::strength;
use crate::{parse, TraceEvent};

#[test]
fn strength_reads_as_x_prints_it() {
    let got: Vec<i32> = ["3", "18", "18/03", "18/**", "19", "25"]
        .map(strength)
        .into();
    assert_eq!(got, [3, 18, 21, 118, 119, 125]);
}

#[test]
fn the_sex_of_a_neuter_is_not_compared() {
    use nethacked_data::MonsterSpeciesId as M;
    let line = |species: M, female: i64| {
        let mut f = crate::state::Fields::new();
        f.insert("species".into(), species.0.into());
        f.insert("female".into(), female.into());
        f
    };
    let diff = |m| crate::monsters::compare_mon(&line(m, 0), &line(m, 1));
    assert!(diff(M::EARTH_ELEMENTAL).is_empty());
    assert_eq!(diff(M::HILL_ORC), ["female"]);
}

/// The display stream answers the word helpers from the `word` records, in their order, and
/// tells what it could not answer or was not asked for.
#[test]
fn a_word_record_is_read_and_replayed() {
    use nethacked_i18n::monnam::display::{DisplaySource, Helper};
    let t = parse("word rndmonnam \"a \\\"quoted\\\" \\\\name\" code=- @ x(y.c:1)\n").unwrap();
    let TraceEvent::Word(helper, word) = &t.events[0] else {
        panic!("{:?}", t.events)
    };
    assert_eq!(
        (*helper, word.text.as_str()),
        (Helper::RndMonNam, "a \"quoted\" \\name")
    );
    assert_eq!(word.code, None);
    let w = SimulationWorld::new_with_seed(5);
    w.display.replay_words(vec![(*helper, word.clone())]);
    let left = crate::words::words_left(&w).expect("a record not asked for");
    assert!(left.contains("C made 1 imagined words"), "{left}");
    let other = w
        .display
        .handle()
        .recorded(Helper::HColor)
        .expect("replayed");
    assert!(other.text.is_empty());
    let asked = crate::words::words_left(&w).expect("another helper's record");
    assert!(asked.contains("the engine asks hcolor"), "{asked}");
}
