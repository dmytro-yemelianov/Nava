//! Card R1 of M8a: the Oracle, Death and the novels, where the replayed scenes
//! `r1-*` end or compare no state.

use nethacked_data::{ItemKindId as K, MonsterSpeciesId as M};
use nethacked_sim::events::GameEvent;
use nethacked_sim::{ActionAst, Buc, SimulationWorld};

use crate::y1_form_tests::pack_hero::{carry_spe, hero, index, lines};
use nethacked_core::Reply;
use walk::{at, spawn};

#[allow(dead_code)]
#[path = "support/one_hero.rs"]
mod one_hero;
#[path = "support/walk.rs"]
mod walk;

/// The pages and lines of one chat with `species`, whose offers get `replies`.
fn chat(w: &mut SimulationWorld, species: M, replies: &[Reply]) -> Vec<GameEvent> {
    let mut there = w.arena.actors.iter().filter(|(_, a)| a.coord == at(11, 5));
    let mon = there.next().map(|(id, _)| id).unwrap_or_else(|| {
        let mon = spawn(w, species, at(11, 5));
        w.arena.actors[mon].is_peaceful = true;
        mon
    });
    let mut events = Vec::new();
    w.domonnoise(mon, &mut events);
    for reply in replies {
        events.extend(w.step_player_action(ActionAst::Answer(reply.clone())));
    }
    events
}

fn page(events: &[GameEvent]) -> &[String] {
    let found = events.iter().find_map(|e| match e {
        GameEvent::Page { lines, .. } => Some(lines),
        _ => None,
    });
    found.expect("a page")
}

// C: rumors.c doconsult, outoracle
#[test]
fn the_oracle_tells_none_twice_and_the_first_of_a_kind_teaches() {
    let mut w = hero();
    w.player_gold = 5000;
    let major = [Reply::No, Reply::Yes];
    let mut told = Vec::new();
    for n in 1..=3 {
        let events = chat(&mut w, M::ORACLE, &major);
        told.push(page(&events).to_vec());
        let oracles = &w.progress.history.oracles;
        assert_eq!(oracles.count(), nethacked_data::lore::ORACLES.len() - n);
        assert_eq!(oracles.loc[0], 0, "the special one stays");
    }
    told.sort();
    told.dedup();
    assert_eq!(told.len(), 3);
    // 550 / 10, once, and C keeps it below the second level to come
    assert_eq!((w.progress.exp, w.arena.actors[w.player_id].level), (39, 2));
    chat(&mut w, M::ORACLE, &[Reply::Yes]);
    assert_eq!(w.progress.exp, 41, "a minor one after a major: 50 / 25");
    assert!(w.progress.history.minor_oracle && w.progress.history.major_oracle);
}

// C: rumors.c doconsult
#[test]
fn a_part_of_the_price_buys_the_special_oracle() {
    let mut w = hero();
    w.player_gold = 60;
    let events = chat(&mut w, M::ORACLE, &[Reply::No, Reply::Yes]);
    assert_eq!(page(&events)[1], nethacked_data::lore::ORACLES[0][0]);
    assert_eq!((w.player_gold, w.progress.exp), (0, 0));
    assert!(w.progress.history.major_oracle);
    // 50 pieces or less, and she offers no major one
    w.player_gold = 50;
    chat(&mut w, M::ORACLE, &[Reply::No]);
    assert!(w.pending_question().is_none());
}

// C: files.c choose_passage, read_tribute; spell.c study_book
#[test]
fn a_novel_shows_each_passage_before_any_again() {
    let mut w = hero();
    let id = carry_spe(&mut w, K::SPE_NOVEL, Buc::Uncursed, 0);
    w.arena.items[id].obj.novelidx = Some(8); // Eric, of nine passages
    let mut seen = Vec::new();
    for _ in 0..9 {
        let item = index(&w, id);
        seen.push(page(&w.step_player_action(ActionAst::Read(item))).to_vec());
    }
    seen.sort();
    seen.dedup();
    assert_eq!(seen.len(), 9);
    assert_eq!(w.conducts.literate, 9);
    assert!(w.progress.history.read_tribute);
    assert_eq!(w.progress.exp, 20, "only once");
}

// C: sounds.c domonnoise
#[test]
fn death_speaks_of_her_novel_once() {
    let mut w = hero();
    let id = carry_spe(&mut w, K::SPE_NOVEL, Buc::Uncursed, 0);
    w.arena.items[id].obj.novelidx = Some(3);
    let said = lines(&chat(&mut w, M::DEATH, &[]));
    assert_eq!(
        said,
        ["AH, SO YOU HAVE A COPY OF /MORT/.  I MAY HAVE BEEN MISQUOTED THERE."]
    );
    let again = lines(&chat(&mut w, M::DEATH, &[]));
    assert!(!again[0].contains("COPY OF /MORT/"), "{again:?}");
}
