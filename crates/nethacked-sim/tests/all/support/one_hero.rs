//! The one place where a test world of a hero alone is made: `PetType::None`,
//! so that no draw of `makedog` (C allmain.c:814) stands between the seed and
//! the test. A change to the new game's draws then moves none of them.
//! Worlds that replay a C trace do not come from here: they keep the pet C has.

use nethacked_data::ruleset::{Ruleset, RulesetRef};
use nethacked_data::{CharacterConfig, PetType};
use nethacked_sim::world::{SimulationWorld, Stream};

/// The default hero of `seed`, without a pet.
pub fn new(seed: u64) -> SimulationWorld {
    with(seed, CharacterConfig::default())
}

/// The hero of `config` on `seed`, without a pet (whatever `config.pettype` says).
pub fn with(seed: u64, config: CharacterConfig) -> SimulationWorld {
    let config = CharacterConfig {
        pettype: PetType::None,
        ..config
    };
    untold(seed, config)
}

/// A new game without the legend, whose draws (C `com_pager`) would else come between the
/// seed and the test.
pub fn untold(seed: u64, config: CharacterConfig) -> SimulationWorld {
    let mut stream = Stream::from(seed);
    stream.start.set("!legacy");
    let (rules, of) = (Ruleset::vanilla(), RulesetRef::vanilla());
    SimulationWorld::new_with_character_and_ruleset(stream, config, rules, of)
}

/// Every draw from here on comes from `seed`: what a new game drew before a world was staged
/// no longer moves the test.
#[allow(dead_code)] // not every test that has this hero stages her world
pub fn dice(w: &mut SimulationWorld, seed: u64) {
    w.rng = Stream::from(seed).rng;
}
