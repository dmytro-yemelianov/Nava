//! A question that goes on after a save and a load, and what time it takes.
#![allow(dead_code)] // each test file uses its part

use nava_core::Reply;
use nava_data::Ruleset;
use nava_sim::{ActionAst, SimulationWorld};

use crate::y1_form_tests::pack_hero::act;

pub fn loaded(w: &SimulationWorld) -> SimulationWorld {
    let saved = w.to_save_json().expect("save");
    SimulationWorld::from_save_json(&saved, Ruleset::vanilla(), &w.ruleset_ref).expect("load")
}

/// The answer, given after a save and a load.
pub fn answer(w: &mut SimulationWorld, reply: Reply) -> Vec<String> {
    *w = loaded(w);
    act(w, ActionAst::Answer(reply))
}

/// When the next move begins, and what of this one is left.
pub fn clock(w: &SimulationWorld) -> (u64, u32) {
    (w.scheduler.turn, w.scheduler.hero_energy)
}
