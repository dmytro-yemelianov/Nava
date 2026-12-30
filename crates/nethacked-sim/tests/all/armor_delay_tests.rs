//! The turns of the armor's delay before a command, and the question that one of them asks.
//! C reads no command while `gm.multi` is negative (allmain.c moveloop_core).

use nethacked_arena::ItemLocation;
use nethacked_core::Reply;
use nethacked_sim::{
    ActionAst, Buc, CharacterConfig, ItemKindId, RoleId, SimulationWorld, WornMask,
};
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

/// A Barbarian with teleportitis and control over it, her ring mail (delay 5) coming off.
fn disrobing() -> SimulationWorld {
    let config = CharacterConfig {
        role: RoleId::Barbarian,
        ..Default::default()
    };
    let mut w = SimulationWorld::new_with_character(1, config);
    for (kind, mask) in [
        (ItemKindId::RIN_TELEPORTATION, WornMask::W_RINGL),
        (ItemKindId::RIN_TELEPORT_CONTROL, WornMask::W_RINGR),
    ] {
        let at = ItemLocation::CarriedBy(w.player_id);
        let ring = w.ruleset.create_item_record_by_id(kind, at, Buc::Uncursed);
        let ring = w.arena.spawn_item(ring.unwrap());
        w.setworn(Some(ring), mask);
    }
    w.step_player_action(ActionAst::TakeOff(2));
    assert!(w.armor_delay_runs());
    w
}

/// [`disrobing`] on a stream in which the turn `nth` of the rest asks where to go, and the
/// world as that turn leaves it.
fn asked_on_the_way(nth: u32) -> (SimulationWorld, SimulationWorld) {
    let start = disrobing();
    let asks = |seed| {
        let mut w = start.clone();
        w.rng = ChaCha8Rng::seed_from_u64(seed);
        let mut trial = w.clone();
        for turn in 1..=nth {
            assert!(trial.armor_delay_runs());
            trial.step_player_action(ActionAst::Wait);
            if trial.pending_question().is_some() != (turn == nth) {
                return None;
            }
        }
        Some((w, trial))
    };
    (0..20_000).find_map(asks).expect("a stream that asks")
}

#[test]
fn a_question_of_the_delay_comes_before_the_command() {
    // the last of the four turns is the one that ends the delay
    for nth in 1..=4 {
        for command in [ActionAst::Help, ActionAst::Search, ActionAst::Attributes] {
            let (mut w, waited) = asked_on_the_way(nth);
            let turn = w.scheduler.turn;
            w.step_player_action(command.clone());
            let asked = w.pending_question().expect("the turn asks").text;
            assert_eq!(asked, "Where do you want to be teleported?");
            let time = |w: &SimulationWorld| (w.scheduler.turn, w.scheduler.hero_energy);
            assert_eq!(time(&w), time(&waited), "{command:?} was read, turn {nth}");
            w.step_player_action(ActionAst::Answer(Reply::Quit));
            assert!(w.pending_question().is_none(), "{command:?} was never read");
            w.step_player_action(ActionAst::Help);
            assert!(w.dressing().is_none());
            assert_eq!(w.scheduler.turn, turn + 4);
            assert!(w.pending_question().is_some(), "the help is read now");
        }
    }
}
