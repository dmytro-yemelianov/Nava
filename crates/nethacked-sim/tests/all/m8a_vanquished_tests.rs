//! M8a A2: the lists of the vanquished and the genocided by their commands,
//! and the menu of their order. The scenes of `a2-*` compare every order.

use nethacked_core::{ActionAst, Reply};
use nethacked_data::MonsterSpeciesId as M;
use nethacked_sim::world::SimulationWorld;
use nethacked_sim::GameEvent;
use nethacked_types::Locale;

/// Three newts, one jackal and Medusa are dead.
fn after_a_fight() -> SimulationWorld {
    let mut w = SimulationWorld::new_with_seed(5);
    w.ending.died = [(M::NEWT, 3), (M::JACKAL, 1), (M::MEDUSA, 1)].into();
    w
}

fn pages(events: Vec<GameEvent>) -> Vec<Vec<String>> {
    let page = |e| match e {
        GameEvent::Page { lines, .. } => Some(lines),
        _ => None,
    };
    events.into_iter().filter_map(page).collect()
}

/// `command` after the `m` prefix.
fn ask(w: &mut SimulationWorld, command: ActionAst) -> Vec<GameEvent> {
    w.step_menu_requested(command)
}

#[test]
fn the_page_comes_in_the_order_she_picked_and_keeps_it() {
    let mut w = after_a_fight();
    assert!(pages(ask(&mut w, ActionAst::Vanquished)).is_empty());
    let menu = w.pending_question().expect("the menu of the orders");
    let by_count = menu.rows.iter().position(|r| r.letter == 'n').unwrap();
    let picks = Reply::Picks(vec![(by_count, 0)]);
    let picked = pages(w.step_player_action(ActionAst::Answer(picks)));
    assert_eq!(picked[0][1], "  3 newts");
    let again = pages(w.step_player_action(ActionAst::Vanquished));
    assert_eq!(again, picked);
}

#[test]
fn an_escape_keeps_the_order_and_still_shows_the_vanquished() {
    let mut w = after_a_fight();
    ask(&mut w, ActionAst::Vanquished);
    let shown = pages(w.step_player_action(ActionAst::Answer(Reply::Quit)));
    assert_eq!(shown[0][1], "    Medusa");
    assert_eq!(w.options.vanq_sortmode, 0);
}

#[test]
fn an_escape_leaves_the_genocided_out() {
    let mut w = after_a_fight();
    w.genocide(M::NEWT);
    w.genocide(M::JACKAL);
    ask(&mut w, ActionAst::ListGenocided);
    assert_eq!(w.pending_question().expect("the menu").rows.len(), 4);
    let shown = w.step_player_action(ActionAst::Answer(Reply::Quit));
    assert!(pages(shown).is_empty());
}

#[test]
fn an_order_by_count_lists_the_genocided_by_name() {
    let mut w = after_a_fight();
    w.genocide(M::NEWT);
    w.genocide(M::JACKAL);
    w.options.vanq_sortmode = 6;
    let shown = pages(w.step_player_action(ActionAst::ListGenocided));
    assert_eq!(shown[0][1..3], [" jackals", " newts"]);
    assert_eq!(w.options.vanq_sortmode, 6);
}

#[test]
fn the_ukrainian_menu_and_class_headings_have_no_english() {
    let mut w = after_a_fight();
    w.set_locale(Locale::Uk);
    ask(&mut w, ActionAst::Vanquished);
    let menu = w.pending_question().expect("the menu");
    let by_class = menu.rows.iter().position(|r| r.letter == 'c').unwrap();
    let picks = Reply::Picks(vec![(by_class, 0)]);
    let shown = pages(w.step_player_action(ActionAst::Answer(picks)));
    let texts = menu.rows.iter().map(|r| &r.text).chain(&shown[0]);
    for text in texts {
        assert!(!text.contains(|c: char| c.is_ascii_alphabetic()), "{text}");
    }
}
