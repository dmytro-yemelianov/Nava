//! Each yes/no question carries the default of C's own call.

use nethacked_arena::ItemId;
use nethacked_data::choice::CharacterPicks;
use nethacked_data::PetType;
use nethacked_sim::question::{FloorStep, ItemsAsk, MagicAsk, QuestionKind};
use nethacked_sim::{CharacterChoice, ChoiceAsk, SimulationWorld};

fn world() -> (SimulationWorld, ItemId) {
    let w = SimulationWorld::new_with_seed(1);
    let item = w.arena.items.keys().next().expect("a thing");
    (w, item)
}

// C: hack.h y_n, ynq; eat.c floorfood, use_tin_opener; cmd.c domonability; pickup.c loot_mon
#[test]
fn the_letters_of_a_question_do_not_make_its_default() {
    let (w, thing) = world();
    let hero = w.player_id;
    let (kit, step) = (None, FloorStep::Thing(thing));
    for (ask, kind, default) in [
        (ItemsAsk::ContinueEating, QuestionKind::YesNo, Some('n')),
        (
            ItemsAsk::Floor { kit, step },
            QuestionKind::YesNoQuit,
            Some('n'),
        ),
        (
            ItemsAsk::RemoveSaddle { mon: hero },
            QuestionKind::YesNoQuit,
            Some('n'),
        ),
        (
            ItemsAsk::WieldOpener { opener: thing },
            QuestionKind::YesNoQuit,
            Some('q'),
        ),
        (ItemsAsk::HideOrWeb, QuestionKind::Text, Some('q')),
        (ItemsAsk::OfferPick, QuestionKind::Text, None),
        (ItemsAsk::Terrain, QuestionKind::Menu, None),
    ] {
        let mut w = w.clone();
        w.ask_items(ask.clone(), "So?".into(), Vec::new());
        let q = w.pending_question().unwrap();
        assert_eq!((q.kind, q.default), (kind, default), "{ask:?}");
    }
    let mut w = w.clone();
    w.ask_magic(MagicAsk::Offer { corpse: thing }, "So?".into(), Vec::new());
    assert_eq!(w.pending_question().unwrap().default, Some('n'));
}

// C: role.c genl_player_setup
#[test]
fn a_character_is_picked_for_her_by_default() {
    let picks = CharacterPicks::default();
    let mut choice = CharacterChoice::new(3, "a".into(), PetType::Any, picks);
    let mut menu = choice.clone();
    choice.ask(ChoiceAsk::PickForMe, "Shall I?".into(), Vec::new());
    assert_eq!(choice.pending_question().unwrap().default, Some('y'));
    menu.ask(ChoiceAsk::Race, "Pick a race".into(), vec!["human".into()]);
    assert_eq!(menu.pending_question().unwrap().default, None);
}
