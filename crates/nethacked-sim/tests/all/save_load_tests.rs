//! Save/load fidelity: full world JSON round-trip including RNG stream and coord-keyed maps.

use nethacked_core::engraving::{Engraving, EngravingMedium};
use nethacked_sim::{
    Coord, SimulationWorld, CANDROWN_VS_LIQUID, MON_OFF_MAP_BITS, NONFLYER_VS_LIQUID,
    TERRAIN_FALLOUT_MASK,
};
use nethacked_types::{TrapRecord, TrapType};
use rand::RngCore;

#[test]
fn world_roundtrip_preserves_rng_traps_and_engravings() {
    let mut sim = SimulationWorld::new_with_seed(4242);
    let c1 = Coord::new(10, 5).unwrap();
    let c2 = Coord::new(11, 5).unwrap();
    sim.level
        .set_engraving(c1, Engraving::new("Elbereth", EngravingMedium::Dust));
    sim.level
        .traps
        .insert(c2, TrapRecord::new(TrapType::Arrow, c2));
    // Advance RNG away from its seed position.
    for _ in 0..7 {
        sim.rng.next_u32();
    }

    let json = serde_json::to_string(&sim).expect("serialize");
    let mut restored: SimulationWorld = serde_json::from_str(&json).expect("deserialize");

    // Compare as Value so HashMap key order in objects does not matter.
    let v1: serde_json::Value = serde_json::from_str(&json).unwrap();
    let v2: serde_json::Value = serde_json::to_value(&restored).unwrap();
    assert_eq!(v1, v2);

    assert_eq!(
        restored.level.get_engraving(c1).map(|e| e.text.clone()),
        Some("Elbereth".to_string())
    );
    assert_eq!(
        restored.level.traps.get(&c2).map(|t| t.trap_type),
        Some(TrapType::Arrow)
    );
    assert_eq!(sim.rng.next_u64(), restored.rng.next_u64());
}

// C 5.0.1: monst.h MON_OFF_MAP_BITS, TERRAIN_FALLOUT_MASK, mtimed_sleep; you.h failed_wishes
#[test]
fn a_save_keeps_the_terrain_marks_the_timed_sleep_and_the_failed_wishes() {
    let mut sim = SimulationWorld::new_with_seed(4242);
    let marks = NONFLYER_VS_LIQUID | CANDROWN_VS_LIQUID;
    // a marked monster is still on the map
    assert_eq!(marks & !TERRAIN_FALLOUT_MASK, 0);
    assert_eq!(MON_OFF_MAP_BITS, 0x27f);
    assert_eq!(marks & MON_OFF_MAP_BITS, 0);

    let hero = sim.player_id;
    let (mon, _) = sim.arena.actors.iter().find(|(id, _)| *id != hero).unwrap();
    assert!(!sim.arena.actors[mon].mon.mtimed_sleep);
    assert_eq!(sim.attack.pending_terrain_effects, 0);
    assert_eq!(sim.conducts.failed_wishes, 0);
    sim.arena.actors[mon].mon.mtimed_sleep = true;
    sim.arena.actors[mon].mon.mstate |= marks;
    sim.attack.pending_terrain_effects = marks;
    sim.conducts.failed_wishes = 2;

    let back = SimulationWorld::from_save_json(
        &sim.to_save_json().unwrap(),
        nethacked_data::ruleset::Ruleset::vanilla(),
        &nethacked_data::ruleset::RulesetRef::vanilla(),
    )
    .unwrap();
    assert_eq!(back.arena.actors[mon].mon, sim.arena.actors[mon].mon);
    assert_eq!(back.attack.pending_terrain_effects, marks);
    assert_eq!(back.conducts, sim.conducts);
}
