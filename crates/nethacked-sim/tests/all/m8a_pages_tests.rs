//! M8a X3: the commands of the lists and pages, and their questions.

use nethacked_core::{ActionAst, Reply};
use nethacked_sim::question::QuestionKind;
use nethacked_sim::world::SimulationWorld;

fn answer(w: &mut SimulationWorld, reply: Reply) {
    w.step_player_action(ActionAst::Answer(reply));
}

#[test]
fn the_pages_take_no_time() {
    let mut w = SimulationWorld::new_with_seed(5);
    let turn = w.scheduler.turn;
    for page in [
        ActionAst::Attributes,
        ActionAst::Conduct,
        ActionAst::Vanquished,
        ActionAst::Chronicle,
    ] {
        w.step_player_action(page);
    }
    assert_eq!(w.scheduler.turn, turn);
}

#[test]
fn the_order_picked_from_the_menu_is_kept() {
    let mut w = SimulationWorld::new_with_seed(5);
    w.set_vanq_order(true);
    let view = w.pending_question().expect("a menu");
    assert_eq!(view.kind, QuestionKind::Menu);
    let letters: String = view.rows.iter().map(|r| r.letter).collect();
    assert_eq!(letters, "tdacnz");
    answer(&mut w, Reply::Picks(vec![(4, 0)]));
    assert!(w.pending_question().is_none());
    assert_eq!(w.options.vanq_sortmode, 6);
    w.set_vanq_order(false);
    let view = w.pending_question().expect("a menu");
    assert_eq!(view.rows.len(), 4);
    assert_eq!(view.rows[2].text, "alphabetically");
}

#[test]
fn the_oracles_offers_name_their_price() {
    let mut w = SimulationWorld::new_with_seed(5);
    let oracle = w.player_id;
    w.ask_consultation(oracle, false);
    let view = w.pending_question().expect("an offer");
    assert_eq!(view.kind, QuestionKind::YesNoQuit);
    assert_eq!(
        view.text,
        "\"Wilt thou settle for a minor consultation?\" (50 zorkmids)"
    );
    w.ask_consultation(oracle, true);
    let view = w.pending_question().expect("an offer");
    assert_eq!(view.kind, QuestionKind::YesNo);
    assert_eq!(
        view.text,
        "\"Then dost thou desire a major one?\" (550 zorkmids)"
    );
    answer(&mut w, Reply::No);
    assert!(w.pending_question().is_none());
}
