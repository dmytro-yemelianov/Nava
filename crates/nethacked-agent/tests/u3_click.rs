//! A click on the map is the command that C's mouse click is.

use nethacked_agent::{AgentSession, Answer, Command, Reply};
use nethacked_sim::SimulationWorld;
use nethacked_types::{Coord, Direction, DoorState, Tile};

const HERO: Coord = Coord::new_unchecked(40, 11);
const EAST: Coord = Coord::new_unchecked(41, 11);

/// The hero on a floor square, the one east of her `east`.
fn session(here: Tile, east: Tile) -> AgentSession {
    let mut w = SimulationWorld::new_with_seed(5);
    let others: Vec<_> = (w.arena.actors.iter())
        .filter(|(_, a)| !a.is_player)
        .map(|(id, _)| id)
        .collect();
    others.into_iter().for_each(|id| {
        w.arena.destroy_actor(id);
    });
    w.arena.items = Default::default();
    w.level.traps.clear();
    w.arena.actors[w.player_id].coord = HERO;
    w.level.set_tile(HERO, here);
    w.level.set_tile(EAST, east);
    AgentSession::new_with_world(w).unwrap()
}

fn door(state: DoorState) -> Tile {
    Tile::Door {
        state,
        trapped: false,
    }
}

// C: cmd.c domouseaction, at the hero
#[test]
fn a_click_on_the_hero_takes_the_stairs_or_rests() {
    let click = |here| session(here, Tile::Room).click_command(HERO).0;
    assert_eq!(click(Tile::Stairs { up: false }), Command::Down);
    assert_eq!(click(Tile::Stairs { up: true }), Command::Up);
    assert_eq!(click(Tile::Room), Command::Wait);
    assert_eq!(click(Tile::Throne { looted: false }), Command::Sit);
}

// C: cmd.c domouseaction, beside the hero
#[test]
fn a_click_beside_her_kicks_opens_searches_or_steps() {
    let click = |east| session(Tile::Room, east).click_command(EAST);
    let way = vec![Answer::Direction(Direction::East)];
    let locked = click(door(DoorState::Locked));
    assert_eq!(locked, (Command::Kick, way.clone()));
    assert_eq!(click(door(DoorState::Closed)), (Command::Open, way));
    assert_eq!(click(Tile::Stone).0, Command::Search);
    assert_eq!(click(Tile::Room).0, Command::Move(Direction::East));
}

// C: cmd.c domouseaction, dotravel_target
#[test]
fn a_far_click_travels_without_a_question() {
    let far = Coord::new_unchecked(45, 11);
    let mut s = session(Tile::Room, Tile::Room);
    for x in 42..=45 {
        let at = Coord::new_unchecked(x, 11);
        s.world_mut().level.set_tile(at, Tile::Room);
    }
    let (command, answers) = s.click_command(far);
    assert_eq!((&command, &answers[..]), (&Command::Retravel, &[][..]));
    let Reply::Done { messages, .. } = s.command(command, &answers) else {
        panic!("it asks nothing");
    };
    assert_eq!(messages, Vec::<String>::new());
    assert_eq!(s.world().hero_coord(), far);
}
