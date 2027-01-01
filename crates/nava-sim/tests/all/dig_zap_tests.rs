//! M7b K1: the wand of digging (C dig.c `zap_dig`): how far it goes on a
//! level of rooms and on one of mazes. The traces `zd-*` hold the rest.

#[allow(dead_code)]
#[path = "support/one_hero.rs"]
mod one_hero;
#[path = "support/stacks.rs"]
mod stacks;

use nava_data::symbols::cmap;
use nava_data::ItemKindId as K;
use nava_sim::events::{BriefGlyph, GameEvent};
use nava_sim::sight::UTrapType;
use nava_sim::{ActionAst, SimulationWorld};
use nava_types::{Coord, Direction, DoorState, Locale, Tile, WallType};
use stacks::{act, carry, hero, index, HERE};

const WALL: Tile = Tile::Wall {
    typ: WallType::Vertical,
};

fn at(dx: usize) -> Coord {
    Coord::new_unchecked(HERE.x + dx, HERE.y)
}

/// The hero with walls 2, 4 and 6 squares east of her zaps `dir`.
fn zapped(w: &mut SimulationWorld, dir: Direction) -> Vec<String> {
    for dx in [2, 4, 6] {
        w.level.set_tile(at(dx), WALL);
    }
    let wand = carry(w, K::WAN_DIGGING, 1);
    w.arena.items[wand].enchantment = 4;
    let (item_index, expected_item) = (index(w, wand) as u32, Some(wand));
    act(
        w,
        ActionAst::ZapSelectedWand {
            item_index,
            expected_item,
            dir,
            energy: 6,
        },
    )
}

fn walls(w: &SimulationWorld) -> usize {
    let wall = |dx: &usize| w.level.get_tile(at(*dx)).is_wall();
    [2, 4, 6].iter().filter(|dx| wall(dx)).count()
}

#[test]
fn a_maze_loses_one_wall_and_a_level_of_rooms_two_at_least() {
    let mut w = hero();
    zapped(&mut w, Direction::East);
    assert!(walls(&w) <= 1, "8 squares or more, a wall counts for 3");
    let mut w = hero();
    w.level.flags.is_maze_lev = true;
    zapped(&mut w, Direction::East);
    assert_eq!(walls(&w), 2);
    assert_eq!(*w.level.get_tile(at(2)), Tile::Room);
}

#[test]
fn an_undiggable_wall_of_a_maze_glows() {
    let mut w = hero();
    w.set_locale(Locale::Uk);
    w.level.flags.is_maze_lev = true;
    w.level.sq.entry(at(2)).or_default().nondiggable = true;
    let said = zapped(&mut w, Direction::East);
    assert_eq!(said, ["Стіна спалахує й гасне."]);
    assert_eq!(walls(&w), 3);
}

#[test]
fn a_zap_at_the_ceiling_brings_a_rock_down() {
    let mut w = hero();
    let said = zapped(&mut w, Direction::Up);
    assert_eq!(
        said[..2],
        [
            "You loosen a rock from the ceiling.",
            "It falls on your head!"
        ]
    );
    let rock = w.arena.items_at_floor(HERE);
    assert_eq!(rock.len(), 1);
    assert_eq!(w.otyp(rock[0]), Some(K::ROCK));
}

// C: zap.c zap_dig, display.c tmp_at(DISP_BEAM)
#[test]
fn the_beam_is_drawn_on_the_squares_it_passes() {
    let mut w = hero();
    for dx in 1..6 {
        w.level.set_tile(at(dx), Tile::Room);
    }
    w.level.set_tile(at(6), WALL);
    let wand = carry(&mut w, K::WAN_DIGGING, 1);
    w.arena.items[wand].enchantment = 4;
    let events = w.step_player_action(ActionAst::ZapSelectedWand {
        item_index: index(&w, wand) as u32,
        expected_item: Some(wand),
        dir: Direction::East,
        energy: 6,
    });
    let beam = BriefGlyph::Cmap(cmap::S_digbeam as u16);
    let drawn = events.iter().find_map(|e| match e {
        GameEvent::BriefDrawn { glyph, squares } if *glyph == beam => Some(squares.clone()),
        _ => None,
    });
    assert_eq!(drawn.expect("a beam")[..3], [at(1), at(2), at(3)]);
}

/// She is in a pit, `tile` is east of her, and she zaps that way.
fn zapped_in_a_pit(tile: Tile) -> (SimulationWorld, Vec<String>) {
    let mut w = hero();
    let pit = nava_types::TrapRecord::new(nava_types::TrapType::Pit, HERE);
    w.level.traps.insert(HERE, pit);
    (w.plight.utrap, w.plight.utraptype) = (5, UTrapType::Pit);
    w.level.set_tile(at(1), tile);
    let said = zapped(&mut w, Direction::East);
    (w, said)
}

// C: dig.c adj_pit_checks, room->flags = 0
#[test]
fn a_pit_beside_hers_takes_the_door_away() {
    for state in [DoorState::Closed, DoorState::Locked] {
        let (w, _) = zapped_in_a_pit(Tile::Door {
            state,
            trapped: true,
        });
        let gone = Tile::Door {
            state: DoorState::NoDoor,
            trapped: false,
        };
        assert_eq!(*w.level.get_tile(at(1)), gone);
        assert!(w.level.traps.contains_key(&at(1)), "a pit in the doorway");
    }
    let (_, said) = zapped_in_a_pit(WALL);
    assert_eq!(
        said[..1],
        ["The foundation is too hard to dig through from this angle."]
    );
}

// C: dig.c adj_pit_checks, room->flags = 0
#[test]
fn what_stands_beside_her_pit_forgets_its_flags() {
    let fountain = |looted| Tile::Fountain {
        looted,
        warned: looted,
        blessed: true,
    };
    let (w, said) = zapped_in_a_pit(fountain(true));
    assert_eq!(
        said[..1],
        ["The fountain's supporting structures remain intact."]
    );
    assert_eq!(*w.level.get_tile(at(1)), fountain(false));
}
