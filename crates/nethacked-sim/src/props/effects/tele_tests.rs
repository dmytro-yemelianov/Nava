//! The two flags of `teleds`, against C teleport.c:448-515 and ball.c
//! `drag_ball`.

use nethacked_types::{Coord, Tile};

use super::Teleds;
use crate::events::GameEvent;
use crate::world::SimulationWorld;

const HERE: Coord = Coord::new_unchecked(20, 10);
const EAST: Coord = Coord::new_unchecked(21, 10);

/// The hero alone on a floor of 9 by 9, punished, the ball two squares west
/// of her and the chain between them.
fn punished() -> SimulationWorld {
    let mut w = SimulationWorld::new_with_seed(1);
    w.arena.actors.retain(|id, _| id == w.player_id);
    w.level = nethacked_dungeon::DungeonLevel::new_solid(Tile::Stone);
    for (x, y) in (16..=24).flat_map(|x| (6..=14).map(move |y| (x, y))) {
        w.level.set_tile(Coord::new_unchecked(x, y), Tile::Room);
    }
    w.arena.actors[w.player_id].coord = Coord::new_unchecked(18, 10);
    w.punish(None, &mut Vec::new());
    for x in [19, 20] {
        let to = Coord::new_unchecked(x, 10);
        w.teleds_by(to, Teleds::ALLOW_DRAG, &mut Vec::new());
    }
    assert_eq!((w.hero_coord(), ball_and_chain(&w)), (HERE, (18, 19)));
    w
}

/// The columns of the ball and the chain, which lie in her row.
fn ball_and_chain(w: &SimulationWorld) -> (usize, usize) {
    let column = |id: Option<nethacked_arena::ItemId>| {
        let at = w.floor_of(id.expect("punished")).expect("on the floor");
        assert_eq!(at.y, HERE.y);
        at.x
    };
    (column(w.worn.uball), column(w.worn.uchain))
}

fn materializes(events: &[GameEvent]) -> bool {
    let is = |e: &GameEvent| matches!(e, GameEvent::LogMessage { text } if text.starts_with("You materialize"));
    events.iter().any(is)
}

// C: teleport.c teleds: TELEDS_ALLOW_DRAG alone says whether she may drag the
// ball to the next square, TELEDS_TELEPORT alone whether she materializes
#[test]
fn the_flags_of_teleds_are_two() {
    for (flags, bc, told) in [
        (Teleds::NO_FLAGS, (21, 21), false),
        (Teleds::TELEPORT, (21, 21), true),
        (Teleds::ALLOW_DRAG, (19, 20), false),
        (Teleds::DRAG_TELEPORT, (19, 20), true),
    ] {
        let mut w = punished();
        let mut events = Vec::new();
        w.teleds_by(EAST, flags, &mut events);
        assert_eq!(w.hero_coord(), EAST);
        assert_eq!(ball_and_chain(&w), bc, "{flags:?}");
        assert_eq!(materializes(&events), told, "{flags:?}");
    }
}

// C: teleport.c teleds: a ball that is still in range stays, and one too far
// to drag comes along, whatever the flags
#[test]
fn a_ball_in_range_stays_and_a_far_one_comes_along() {
    for flags in [Teleds::NO_FLAGS, Teleds::DRAG_TELEPORT] {
        let mut w = punished();
        let near = Coord::new_unchecked(17, 10);
        w.teleds_by(near, flags, &mut Vec::new());
        assert_eq!(ball_and_chain(&w).0, 18, "{flags:?}");
        let far = Coord::new_unchecked(24, 10);
        w.teleds_by(far, flags, &mut Vec::new());
        assert_eq!(ball_and_chain(&w), (24, 24), "{flags:?}");
    }
}
