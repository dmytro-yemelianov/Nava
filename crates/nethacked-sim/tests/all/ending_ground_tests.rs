//! What the end and the bones stand on: C files.c `set_bonesfile_name`, bones.c
//! `getbones`' refusal of a bad file, the two halves of end.c `really_done` and the
//! host's time.

use nethacked_core::engraving::{Engraving, EngravingMedium};
use nethacked_sim::bones::BonesBody;
use nethacked_sim::{EndHow, GameEvent, Killer, SimulationWorld, StoredLevel};
use nethacked_types::Locale;
#[allow(dead_code)]
#[path = "support/one_hero.rs"]
mod one_hero;

fn hero(seed: u64) -> SimulationWorld {
    let mut w = one_hero::new(seed);
    w.set_locale(Locale::En);
    w
}

fn body_of(w: &SimulationWorld) -> BonesBody {
    BonesBody {
        fruits: Default::default(),
        level: StoredLevel {
            level: w.level.clone(),
            monsters: Vec::new(),
            items: Vec::new(),
            tmstamp: 3,
        },
        worms: Default::default(),
        timers: Vec::new(),
    }
}

fn said(events: &[GameEvent]) -> Vec<&str> {
    let lines = events.iter().filter_map(|e| match e {
        GameEvent::LogMessage { text } => Some(text.as_str()),
        _ => None,
    });
    lines.collect()
}

// C: files.c set_bonesfile_name: the dungeon's letter, the role in the Quest else "0",
// ".", the special level's letter else the level's number
#[test]
fn the_key_of_a_level_is_cs_name_of_its_bones() {
    let w = hero(1);
    let id = w.bonesid(w.u_uz());
    assert_eq!(id, "D0.1");
}

// C: bones.c getbones, savebones: none is made where one lies; a file that cannot be read
// says C's line and is deleted
#[test]
fn a_bad_bones_file_is_refused_with_cs_line_and_deleted() {
    let mut w = hero(2);
    let id = w.bonesid(w.u_uz());
    let mut events = Vec::new();
    assert!(w.keep_bones(&id, &body_of(&w), &mut events));
    assert!(!w.keep_bones(&id, &body_of(&w), &mut events));
    let file = w.bones_file(&id).expect("kept").to_string();
    assert!(matches!(&events[..], [GameEvent::BonesMade { .. }]));
    let body = w.open_bones(&id, &mut events).expect("this level's");
    assert_eq!(body.expect("a body").level.tmstamp, 3);
    // the file of one level under the name of another is C's trickery, B2's to tell
    w.give_bones("D0.2", file.clone());
    assert_eq!(w.open_bones("D0.2", &mut events).err(), Some(id.clone()));
    // cut short, or edited by hand
    for bad in [
        &file[..file.len() / 2],
        &file.replace("\"tmstamp\":3", "\"tmstamp\":4"),
    ] {
        w.give_bones(id.clone(), bad);
        let mut events = Vec::new();
        assert!(w.open_bones(&id, &mut events).expect("refused").is_none());
        assert_eq!(
            said(&events),
            ["Discarding unusable bones; no need to panic..."]
        );
        assert!(events
            .iter()
            .any(|e| matches!(e, GameEvent::BonesTaken { .. })));
        assert!(w.bones_file(&id).is_none());
    }
}

// C: end.c really_done: what the disclosure shows is before the score is counted; a host
// that asks nothing gets both halves at once
#[test]
fn the_end_waits_for_its_second_half_only_where_the_host_asks() {
    let end = |waits| {
        let mut w = hero(3);
        w.set_end_waits(waits);
        w.player_gold = 100;
        w.end_game(EndHow::Quit, Killer::by("starvation"));
        w
    };
    let asked_nothing = end(false);
    let mut asked = end(true);
    let counted = asked_nothing.score_experience();
    assert!(counted > 0);
    assert_eq!(asked.score_experience(), 0, "not yet counted");
    assert_eq!(asked.game_end().expect("ended").score, counted);
    asked.finish_end(true);
    assert_eq!(asked.score_experience(), counted);
    asked.finish_end(true);
    assert_eq!(asked.score_experience(), counted, "once");
}

// C: allmain.c newgame `ubirthday`, end.c `urealtime.finish_time`: the host's clock
#[test]
fn the_game_keeps_the_time_it_began_and_the_end_has_the_hosts() {
    let mut w = hero(4);
    w.start_session(1_000);
    w.start_session(2_000);
    w.set_time(3_000);
    w.end_game(EndHow::Quit, Killer::by("starvation"));
    assert_eq!(w.progress.history.birthday, Some(1_000));
    assert_eq!(w.game_end().expect("ended").endtime, Some(3_000));
}

// GR38-5. C: engrave.c rest_engravings, which counts the blanks itself
#[test]
fn a_text_that_begins_beyond_its_line_is_refused() {
    let mut w = hero(5);
    let id = w.bonesid(w.u_uz());
    let mut kept = |off: usize| {
        let mut body = body_of(&w);
        let mut text = Engraving::new("ad aerarium", EngravingMedium::Dust);
        text.off = off;
        body.level.level.engravings.insert(w.hero_coord(), text);
        let mut events = Vec::new();
        assert!(w.keep_bones(&id, &body, &mut events));
        let whole = w
            .open_bones(&id, &mut events)
            .expect("this level's")
            .is_some();
        w.take_bones(&id, &mut events);
        whole
    };
    assert!(kept(3));
    assert!(!kept(usize::MAX) && !kept(1 << 40));
}
