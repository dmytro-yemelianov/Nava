//! `m _`: the menu of where to travel (C cmd.c `dotravel`, getpos.c `getpos_menu`).

use nethacked_core::Reply;
use nethacked_data::ItemKindId as K;
use nethacked_sim::{ActionAst, SimulationWorld};
use nethacked_types::{Coord, Locale, Tile};

#[allow(dead_code)]
#[path = "support/one_hero.rs"]
mod one_hero;
#[path = "support/pack.rs"]
mod pack;

const APPLE: Coord = Coord::new_unchecked(16, 5);
const STAIRS: Coord = Coord::new_unchecked(12, 7);

fn hall() -> SimulationWorld {
    let mut w = pack::hero();
    w.moveloop.debug_mongen = true; // C iflags.debug_mongen: no monster comes
    pack::floor(&mut w, K::APPLE, 1, APPLE);
    w.level.set_tile(STAIRS, Tile::Stairs { up: false });
    w.update_memory();
    w
}

/// `m _`: what it says, and the title and the rows of the menu that is open then.
fn m_travel(w: &mut SimulationWorld) -> (Vec<String>, Option<(String, Vec<String>)>) {
    let said = w.step_menu_requested(ActionAst::Travel(w.hero_coord()));
    let menu = w.pending_question().map(|q| {
        let rows = q.rows.iter().map(|r| format!("{} - {}", r.letter, r.text));
        (q.text.clone(), rows.collect())
    });
    (pack::lines(&said), menu)
}

#[test]
fn the_menu_names_what_is_in_view_and_she_walks_to_the_pick() {
    let mut w = hall();
    let (said, menu) = m_travel(&mut w);
    assert!(said.is_empty(), "{said:?}");
    let (title, rows) = menu.expect("a menu");
    let c = "Pick an interesting thing in view for travel destination";
    assert_eq!(title, c);
    // the nearest first
    assert_eq!(rows, ["a - staircase down", "b - an apple"]);
    let turn = w.scheduler.turn;
    pack::act(&mut w, ActionAst::Answer(Reply::Picks(vec![(1, 0)])));
    assert_eq!(w.hero_coord(), APPLE);
    assert!(w.scheduler.turn >= turn + 5, "each step takes its time");
    assert!(w.pending_question().is_none());
}

#[test]
fn a_menu_that_is_left_takes_no_time() {
    let mut w = hall();
    m_travel(&mut w);
    let turn = w.scheduler.turn;
    let said = pack::act(&mut w, ActionAst::Answer(Reply::Quit));
    assert!(said.is_empty(), "{said:?}");
    assert_eq!((w.hero_coord(), w.scheduler.turn), (pack::HERE, turn));
    // no goal was set
    let again = pack::act(&mut w, ActionAst::Retravel);
    assert_eq!(again, ["No travel destination set."]);
}

/// C `getpos_coords`: `whatis_coord` puts the place after the name.
#[test]
fn the_rows_tell_the_place_when_the_option_asks_for_it() {
    let mut w = hall();
    assert!(w.set_option("whatis_coord:map").accepted);
    let (_, menu) = m_travel(&mut w);
    let rows = menu.expect("a menu").1;
    assert_eq!(rows, ["a - staircase down <12,7>", "b - an apple <16,5>"]);
}

#[test]
fn with_nothing_in_view_there_is_no_menu() {
    let mut w = pack::hero();
    w.update_memory();
    let nothing = "You cannot see anything interesting.";
    assert_eq!(m_travel(&mut w), (vec![nothing.into()], None));
    w.set_locale(Locale::Uk);
    let nothing = "Ви не бачите нічого цікавого.";
    assert_eq!(m_travel(&mut w), (vec![nothing.into()], None));
}

/// C `interrupt_multi` stops a count, not a run nor a journey: a hero who gets
/// well on the way walks on, and nothing is said.
#[test]
fn full_health_on_the_way_does_not_stop_a_journey() {
    let mut w = hall();
    let me = w.player_id;
    w.arena.actors[me].level = 30; // C regen_hp: ulevel + Con out of 100 a turn
    let mut healed = 0;
    for trip in 0..20 {
        let hero = &mut w.arena.actors[me];
        hero.hp = hero.max_hp - 1;
        let goal = if trip % 2 == 0 { APPLE } else { pack::HERE };
        let said = pack::act(&mut w, ActionAst::Travel(goal));
        assert_eq!(w.hero_coord(), goal, "trip {trip}: {said:?}");
        assert!(!said.iter().any(|l| l.contains("full health")), "{said:?}");
        healed += u32::from(w.arena.actors[me].hp == w.arena.actors[me].max_hp);
    }
    assert!(healed > 0, "no trip healed her");
}
