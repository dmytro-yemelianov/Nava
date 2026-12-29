//! What the status says of her things and of the ground.

use nethacked_data::ItemKindId as K;
use nethacked_types::{Coord, DoorState, Tile};

use crate::world::SimulationWorld;

/// The hero alone on a floor, with nothing on and nothing in her hands.
fn world() -> SimulationWorld {
    let mut w = SimulationWorld::new_with_seed(1);
    w.arena.actors.retain(|id, _| id == w.player_id);
    w.level = nethacked_dungeon::DungeonLevel::new_solid(Tile::Room);
    w.arena.actors[w.player_id].coord = Coord::new_unchecked(40, 10);
    w.worn = Default::default();
    w
}

// C: botl.c weapon_status
#[test]
fn a_weapon_is_named_by_its_kind_and_its_hands() {
    let mut w = world();
    assert_eq!(w.weapon_status(), "Bare-hnds");
    for (kind, word) in [
        (K::LONG_SWORD, "Sword"),
        (K::TWO_HANDED_SWORD, "2H-Sword"),
        (K::QUARTERSTAFF, "2H-Staff"),
        (K::HALBERD, "2H-Pole"),
        (K::MORNING_STAR, "Mrng-star"),
        (K::AKLYS, "Aklys"),
        (K::CREAM_PIE, "Pie"),
        (K::TIN_OPENER, "Tin-opener"),
    ] {
        w.worn.uwep = Some(w.mksobj(kind, false, false));
        assert_eq!(w.weapon_status(), word);
    }
    w.worn.uwep = Some(w.mksobj(K::LONG_SWORD, false, false));
    w.worn.uswapwep = Some(w.mksobj(K::DAGGER, false, false));
    w.worn.twoweap = true;
    assert_eq!(w.weapon_status(), "Dual-weps");
    w.worn = Default::default();
    w.worn.uarmg = Some(w.mksobj(K::GAUNTLETS_OF_POWER, false, false));
    assert_eq!(w.weapon_status(), "Empty-hnd");
}

// C: botl.c armor_status
#[test]
fn armor_is_one_name_or_the_letters_of_its_pieces() {
    let mut w = world();
    assert_eq!(w.armor_status(), "Naked");
    w.worn.uarmh = Some(w.mksobj(K::FEDORA, false, false));
    assert_eq!(w.armor_status(), "Hat");
    w.worn.uarmc = Some(w.mksobj(K::CLOAK_OF_PROTECTION, false, false));
    assert_eq!(w.armor_status(), "CH+");
    w.worn.uarm = Some(w.mksobj(K::PLATE_MAIL, false, false));
    w.worn.uarms = Some(w.mksobj(K::SMALL_SHIELD, false, false));
    assert_eq!(w.armor_status(), "CAHS+");
}

// C: hack.c classify_terrain
#[test]
fn the_ground_is_the_one_she_saw_here() {
    let mut w = world();
    let here = w.hero_coord();
    let door = |state| Tile::Door {
        state,
        trapped: false,
    };
    for (tile, word) in [
        (Tile::Room, "Floor"),
        (door(DoorState::Open), "Open-door"),
        (door(DoorState::NoDoor), "Doorway"),
        (Tile::IronBars, "Bars"),
        (Tile::Moat, "Moat"),
    ] {
        w.level.set_tile(here, tile);
        w.update_lastseentyp(here.x as i32, here.y as i32);
        assert_eq!(w.terrain_status(), word);
    }
    // the ground went under her unseen
    w.level.set_tile(here, Tile::IronBars);
    assert_eq!(w.terrain_status(), "Moat");
    w.level.set_tile(here, Tile::Pool);
    assert_eq!(w.terrain_status(), "Moat", "a pool's symbol is a moat's");
}
