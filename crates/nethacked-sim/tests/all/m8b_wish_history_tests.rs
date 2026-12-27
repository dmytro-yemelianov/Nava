//! The wishes made before, which the debug mode offers again.

use nethacked_core::Reply;
use nethacked_sim::options::PlayMode;
use nethacked_sim::{ActionAst, SimulationWorld};

fn wish(w: &mut SimulationWorld, line: &str) {
    w.wiz_wish(false);
    w.step_player_action(ActionAst::Answer(Reply::Text(line.into())));
}

fn offered(w: &mut SimulationWorld) -> Vec<String> {
    w.wiz_wish(true);
    let q = w.pending_question().expect("the earlier wishes");
    assert_eq!(q.text, "Wish what?");
    q.rows.into_iter().map(|row| row.text).collect()
}

// C: zap.c wish_history_add, wish_history_menu
#[test]
fn the_earlier_wishes_are_offered_newest_first_and_a_pick_wishes_again() {
    let mut w = SimulationWorld::new_with_seed(7);
    w.play_mode = PlayMode::Debug;
    wish(&mut w, "dagger");
    wish(&mut w, "apple");
    // one that an earlier wish begins is not kept
    wish(&mut w, "Dagger named Sting");
    assert_eq!(offered(&mut w), ["apple", "dagger"]);

    let carried = w.invent().len();
    let daggers = |w: &SimulationWorld| {
        let pack = w.invent();
        pack.iter().map(|&o| w.arena.items[o].quantity).sum::<u32>()
    };
    let before = daggers(&w);
    w.step_player_action(ActionAst::Answer(Reply::Picks(vec![(1, 0)])));
    assert!(daggers(&w) > before || w.invent().len() > carried);
    assert_ne!(
        w.pending_question().map(|q| q.text),
        Some("Wish what?".into())
    );
}
