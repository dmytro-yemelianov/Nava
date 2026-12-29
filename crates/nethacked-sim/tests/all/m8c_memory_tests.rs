//! M8c M1: what the hero's map keeps of light, objects and writing.

#![allow(clippy::duplicate_mod)]
#[path = "support/one_hero.rs"]
mod one_hero;
#[path = "support/walk.rs"]
mod walk;

use nethacked_arena::CorpseSpecies;
use nethacked_core::engraving::{Engraving, EngravingMedium};
use nethacked_data::ItemKindId;
use nethacked_sim::GameEvent;
use nethacked_types::Tile;
use walk::{at, drop_at, room, HERO};

// C: display.c newsym, vision.c vision_recalc (`waslit`)
#[test]
fn a_square_is_remembered_as_lit_as_it_was_seen() {
    let mut w = room();
    let far = at(HERO.0 + 6, HERO.1);
    w.update_memory();
    assert!(w.level.waslit(far));
    w.level.set_lit(far, false);
    assert!(w.level.waslit(far), "until she looks again");
    w.update_memory();
    assert!(!w.level.waslit(far));
}

// C: display.h statue_to_glyph; display.c reset_glyphmap
#[test]
fn a_statue_has_the_letter_of_its_monster() {
    let mut w = room();
    let c = at(HERO.0 + 2, HERO.1);
    let id = drop_at(&mut w, c, ItemKindId::STATUE);
    let newt = CorpseSpecies::Vanilla(nethacked_data::MonsterSpeciesId::NEWT);
    w.arena.items[id].obj.corpsenm = Some(newt);
    w.update_memory();
    assert_eq!(w.remembered_glyph(c).map(|g| g.0), Some(':'));
}

// C: display.c _map_location, feel_location (`erevealed`)
#[test]
fn a_blind_hero_maps_only_the_writing_that_she_can_feel() {
    for (medium, sees, mapped) in [
        (EngravingMedium::Dust, false, false),
        (EngravingMedium::Burned, false, true),
        (EngravingMedium::Dust, true, true),
    ] {
        let mut w = room();
        let here = w.hero_coord();
        w.level
            .engravings
            .insert(here, Engraving::new("ad", medium));
        if !sees {
            w.hero_props
                .get_mut(nethacked_data::Prop::Blinded)
                .intrinsic = 50;
        }
        w.update_memory();
        let ground = w.level.last_seen[&here].ground.expect("her own square");
        assert_eq!(ground.engraving, mapped, "{medium:?} {sees}");
    }
}

// C: invent.c look_here (`Underwater`)
#[test]
fn a_hero_in_the_water_looks_at_its_bottom() {
    let look = |w: &mut nethacked_sim::SimulationWorld| {
        let mut events = Vec::new();
        w.look_here(0, Default::default(), &mut events);
        events.into_iter().find_map(|e| match e {
            GameEvent::LogMessage { text } => Some(text),
            _ => None,
        })
    };
    let mut w = room();
    let here = w.hero_coord();
    w.level.set_tile(here, Tile::Pool);
    w.plight.uinwater = true;
    assert_eq!(look(&mut w).as_deref(), Some("You see no objects here."));
    drop_at(&mut w, here, ItemKindId::DAGGER);
    assert!(look(&mut w).is_some_and(|l| l.contains("dagger")));
}
