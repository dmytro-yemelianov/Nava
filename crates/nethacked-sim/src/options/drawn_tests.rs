//! What `lit_corridor`, `dark_room` and `showdamage` change.

use nethacked_data::symbols::cmap::{S_corr, S_darkroom, S_litcorr, S_room};
use nethacked_types::{Coord, Direction, Tile};

use crate::end::Killer;
use crate::events::GameEvent;
use crate::world::SimulationWorld;

/// The hero alone on a floor; the square east of her.
fn world() -> (SimulationWorld, Coord) {
    let mut w = SimulationWorld::new_with_seed(1);
    w.arena.actors.retain(|id, _| id == w.player_id);
    w.level = nethacked_dungeon::DungeonLevel::new_solid(Tile::Room);
    let here = Coord::new_unchecked(40, 10);
    w.arena.actors[w.player_id].coord = here;
    (w, here.step(Direction::East).expect("on the map"))
}

// C: display.c back_to_glyph (`CORR`)
#[test]
fn lit_corridor_shows_a_corridor_in_sight_as_lit() {
    let (mut w, hall) = world();
    w.level.set_tile(hall, Tile::Corr);
    assert!(w.cansee(hall));
    assert_eq!(w.terrain_sym(hall), S_corr);
    assert!(w.set_option("lit_corridor").accepted);
    assert_eq!(w.terrain_sym(hall), S_litcorr);
}

// C: display.c newsym, a square out of sight
#[test]
fn without_dark_room_a_lit_floor_out_of_sight_stays_lit() {
    let (mut w, _) = world();
    let floor = Coord::new_unchecked(1, 1);
    w.level.lit = Some(vec![vec![false; 21]; 80]);
    w.level.set_waslit(floor, true);
    assert!(!w.cansee(floor));
    assert_eq!(w.darkened(floor, S_room), S_darkroom);
    assert!(w.set_option("!dark_room").accepted);
    assert_eq!(w.darkened(floor, S_room), S_room);
}

// C: hack.c showdamage
#[test]
fn showdamage_tells_each_damage_and_what_is_left() {
    let (mut w, _) = world();
    w.arena.actors[w.player_id].hp = 10;
    let told = |w: &mut SimulationWorld| {
        let mut events = Vec::new();
        w.losehp(3, Killer::by("a test"), &mut events);
        events.contains(&GameEvent::LogMessage {
            text: "[HP -3, 4 left]".into(),
        })
    };
    assert!(!told(&mut w));
    assert!(w.set_option("showdamage").accepted);
    assert!(told(&mut w));
}

// C: display.c magic_map_background, newsym
#[test]
fn a_corridor_mapped_by_magic_is_dark_until_she_sees_it() {
    let (mut w, hall) = world();
    assert!(w.set_option("lit_corridor").accepted);
    let far = Coord::new_unchecked(1, 1);
    w.level.lit = Some(vec![vec![false; 21]; 80]);
    for corridor in [hall, far] {
        w.level.set_tile(corridor, Tile::Corr);
    }
    w.do_mapping(&mut Vec::new());
    assert!(w.cansee(hall) && !w.cansee(far));
    assert_eq!(w.terrain_sym(hall), S_litcorr);
    assert_eq!(w.terrain_sym(far), S_corr);
    assert_eq!(w.lastseen_sym(far), Some(S_corr), "she remembers it dark");
}
