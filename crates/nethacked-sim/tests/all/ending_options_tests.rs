//! The options and questions of a game's end and start: allmain.c's wish of the Amulet and
//! options.c's question about the tutorial.

use nethacked_arena::ItemLocation;
use nethacked_core::Reply;
use nethacked_data::{create_item_record, ItemKindId};
use nethacked_sim::question::PendingQuestion;
use nethacked_sim::{ActionAst, SimulationWorld};
use nethacked_types::{Buc, Locale};
#[allow(dead_code)]
#[path = "support/one_hero.rs"]
mod one_hero;

fn hero(seed: u64) -> SimulationWorld {
    let mut w = one_hero::new(seed);
    w.set_locale(Locale::En);
    w
}

fn asked(w: &SimulationWorld) -> String {
    w.pending_question().map(|q| q.text).unwrap_or_default()
}

// C: allmain.c moveloop_core: `u.uhave.amulet && !u.uevent.amulet_wish`
#[test]
fn the_amulet_gives_one_wish_when_first_carried() {
    let mut w = hero(3);
    let pack = ItemLocation::CarriedBy(w.player_id);
    let amulet = create_item_record(ItemKindId::AMULET_OF_YENDOR, pack, Buc::Uncursed);
    w.arena.spawn_item(amulet);
    w.step_player_action(ActionAst::Wait);
    assert!(
        matches!(w.pending, Some(PendingQuestion::Wish(_))),
        "{}",
        asked(&w)
    );
    assert!(w.progress.history.amulet_wish);
    let turn = w.scheduler.turn;
    w.step_player_action(ActionAst::Answer(Reply::Text("food ration".into())));
    assert_eq!(w.scheduler.turn, turn);
    w.step_player_action(ActionAst::Wait);
    assert!(w.pending.is_none(), "{}", asked(&w));
}

// C: options.c ask_do_tutorial: the menu comes back until she picks or leaves it
#[test]
fn the_tutorial_is_asked_until_answered_and_the_question_is_saved() {
    let mut w = hero(3);
    w.ask_tutorial(false);
    assert_eq!(asked(&w), "Do you want a tutorial?");
    w.step_player_action(ActionAst::Answer(Reply::Picks(Vec::new())));
    assert_eq!(asked(&w), "Do you want a tutorial?");
    let saved = serde_json::to_string(&w).unwrap();
    let mut loaded: SimulationWorld = serde_json::from_str(&saved).unwrap();
    assert_eq!(asked(&loaded), "Do you want a tutorial?");
    loaded.step_player_action(ActionAst::Answer(Reply::Picks(vec![(1, 0)])));
    assert!(loaded.pending.is_none());
}
