//! M8c T1: the tutorial and the explore mode, from a new game's start.

#[path = "support/asked.rs"]
mod asked;

use nethacked_core::Reply;
use nethacked_sim::options::{NewGameOptions, PlayMode};
use nethacked_sim::world::{SimulationWorld, Stream};
use nethacked_sim::{ActionAst, GameEvent, Ruleset, RulesetRef};

use crate::y1_form_tests::pack_hero::act;
use asked::{answer, loaded};

/// A Valkyrie of the options `text`, at the first command of her game.
fn started(text: &str, asks: bool) -> (SimulationWorld, Vec<String>) {
    let mut start = NewGameOptions::default();
    assert!(start.set(text).accepted, "{text}");
    start.asks_tutorial = asks;
    let mut stream = Stream::from(7);
    stream.start = start;
    let config = nethacked_data::CharacterConfig {
        name: "Ann".into(),
        role: nethacked_data::RoleId::Valkyrie,
        race: nethacked_data::RaceId::Human,
        gender: nethacked_data::Gender::Female,
        alignment: nethacked_types::Alignment::Neutral,
        pettype: nethacked_data::PetType::None,
        fruit: String::new(),
    };
    let (rules, of) = (Ruleset::vanilla(), RulesetRef::vanilla());
    let mut w = SimulationWorld::new_with_character_and_ruleset(stream, config, rules, of);
    let events = w.start_session(1_000_000_000);
    (w, said(&events))
}

fn said(events: &[GameEvent]) -> Vec<String> {
    let line = |e: &GameEvent| match e {
        GameEvent::LogMessage { text } => Some(text.clone()),
        _ => None,
    };
    events.iter().filter_map(line).collect()
}

/// The names of the pack.
fn pack(w: &SimulationWorld) -> Vec<String> {
    let names = w.invent().into_iter();
    names.map(|id| w.arena.items[id].name.clone()).collect()
}

// C: options.c ask_do_tutorial; allmain.c maybe_do_tutorial
#[test]
fn the_tutorial_is_offered_only_where_someone_can_answer() {
    for (text, asks, asked) in [
        ("!legacy", false, false),
        ("!legacy", true, true),
        ("!legacy,!tutorial", true, false),
    ] {
        let (w, _) = started(text, asks);
        assert_eq!(w.pending_question().is_some(), asked, "{text} {asks}");
    }
    let (mut w, _) = started("!legacy", true);
    let kit = pack(&w);
    answer(&mut w, Reply::Picks(Vec::new()));
    let again = w.pending_question().expect("she picked nothing");
    assert_eq!(again.rows.len(), 2);
    answer(&mut w, Reply::Picks(vec![(1, 0)]));
    assert!(w.pending_question().is_none());
    assert_eq!((pack(&w), w.scheduler.turn), (kit, 1));
}

// C: nhlua.c nhl_gamestate; dat/nhlib.lua tutorial_turn
#[test]
fn the_tutorial_puts_her_things_aside_and_feeds_her_once() {
    let (mut w, lines) = started("!legacy,tutorial", false);
    assert!(
        lines.iter().any(|l| l == "Entering the tutorial."),
        "{lines:?}"
    );
    assert!(pack(&w).is_empty() && w.progress.tutorial.aside.is_some());
    // C: dat/tut-1.lua's six magic portals, trap.c traps
    let portal = |t: &&nethacked_types::TrapRecord| {
        t.trap_type == nethacked_types::TrapType::MagicPortal
    };
    assert_eq!(w.level.traps.values().filter(portal).count(), 6);
    w.player_nutrition = 147;
    let fed = |lines: Vec<String>| lines.iter().any(|l| l.ends_with("eaten with 'e'"));
    assert!(fed(act(&mut w, ActionAst::Wait)));
    w = loaded(&w); // what is aside is saved with the game
    assert!(!fed(act(&mut w, ActionAst::Wait)));
    let aside = w.progress.tutorial.aside.as_ref().expect("still there");
    let kept = aside
        .pack
        .iter()
        .map(|(id, _)| w.arena.items[*id].name.clone());
    let kept: Vec<_> = kept.collect();
    assert_eq!(kept.len(), pack(&started("!legacy", false).0).len());
}

// C: u_init.c u_init_inventory_attrs (discover)
#[test]
fn a_hero_of_the_explore_mode_starts_with_a_wand_of_wishing() {
    let wishing = |w: &SimulationWorld| pack(w).iter().any(|name| name.contains("wishing"));
    assert!(!wishing(&started("!legacy", false).0));
    assert!(wishing(&started("!legacy,playmode:explore", false).0));
}

// GR38-8. C: restore.c restgamestate (`deferred_X`); allmain.c moveloop_preamble
#[test]
fn a_restored_game_is_asked_about_the_explore_mode_of_the_options() {
    const FRIDAY: i64 = 1_794_528_000; // 2026-11-13
    let friday = "Watch out!  Bad things can happen on Friday the 13th.";
    let restored = |mode, wanted| {
        let mut w = started("!legacy", false).0;
        w.play_mode = mode;
        let mut w = loaded(&w);
        w.restored_under(wanted);
        let told = said(&w.start_session(FRIDAY));
        (w, told)
    };
    for mode in [PlayMode::Normal, PlayMode::Debug] {
        for (reply, after) in [(Reply::Yes, PlayMode::Explore), (Reply::No, mode)] {
            let (mut w, told) = restored(mode, PlayMode::Explore);
            assert!(
                told.len() == 1 && told[0].starts_with("Beware!"),
                "{told:?}"
            );
            assert!(w.pending_question().is_some());
            let told = act(&mut w, ActionAst::Answer(reply));
            assert_eq!(w.play_mode, after);
            assert_eq!(told[1], friday, "{told:?}");
        }
    }
    for (mode, wanted) in [
        (PlayMode::Explore, PlayMode::Explore),
        (PlayMode::Normal, PlayMode::Normal),
    ] {
        let (w, told) = restored(mode, wanted);
        assert!(w.pending_question().is_none());
        assert_eq!(told[0], friday);
    }
}

// GR38-9. C: allmain.c maybe_do_tutorial, after the hero is made
#[test]
fn a_game_loaded_at_the_reroll_still_offers_the_tutorial() {
    let (mut w, _) = started("!legacy,reroll", true);
    assert!(w.rerolling());
    answer(&mut w, Reply::Picks(vec![(0, 0)]));
    let asked = w.pending_question().map(|q| q.text);
    assert_eq!(asked.as_deref(), Some("Do you want a tutorial?"));
}
