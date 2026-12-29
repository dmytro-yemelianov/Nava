//! A click on a square of the map: which command it is.

use nethacked_types::{Coord, Direction, DoorState, Tile};

use crate::identify::is_container;
use crate::travel::TEST_MOVE;
use crate::world::SimulationWorld;

/// What a click stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Click {
    /// `dotravel_target`, whose goal is set: [`nethacked_core::ActionAst::Retravel`].
    Travel,
    Quaff,
    Sit,
    Up,
    Down,
    Loot,
    Pickup,
    Rest,
    /// `dokick` and `doopen`, at the door that way.
    Kick(Direction),
    Open(Direction),
    Search,
    Walk(Direction),
}

impl SimulationWorld {
    /// The command of a click on `at`. It draws nothing and says nothing; a far square is her
    /// goal of travel from now on.
    // C: cmd.c domouseaction
    pub fn domouseaction(&mut self, at: Coord) -> Click {
        let u = self.hero_coord();
        let x = at.x as i32 - u.x as i32;
        let y = at.y as i32 - u.y as i32;
        if !self.options.travel {
            return toward(x, y).map_or(Click::Rest, Click::Walk);
        }
        if x.abs() > 1 || y.abs() > 1 {
            self.set_travel_goal(at);
            return Click::Travel;
        }
        let Some(dir) = direction(x.signum(), y.signum()) else {
            return self.click_here(u);
        };
        let blocked =
            self.actor_at(at).is_none() && !self.test_move(u, (x, y), TEST_MOVE, &mut Vec::new());
        if !blocked {
            return Click::Walk(dir);
        }
        match self.level.get_tile(at) {
            Tile::Door { state, .. } if *state == DoorState::Locked => Click::Kick(dir),
            Tile::Door { state, .. } if *state == DoorState::Closed => Click::Open(dir),
            // C: `typ <= SCORR`
            Tile::Stone
            | Tile::Wall { .. }
            | Tile::Tree { .. }
            | Tile::SecretDoor { .. }
            | Tile::SecretCorr
            | Tile::DrawbridgeWall => Click::Search,
            _ => Click::Walk(dir),
        }
    }

    /// A click on the hero's own square.
    // C: cmd.c domouseaction
    fn click_here(&self, u: Coord) -> Click {
        match self.level.get_tile(u) {
            Tile::Fountain { .. } | Tile::Sink { .. } => return Click::Quaff,
            Tile::Throne { .. } => return Click::Sit,
            Tile::Stairs { up } | Tile::BranchStairs { up, .. } | Tile::Ladder { up } => {
                return if *up { Click::Up } else { Click::Down };
            }
            _ => {}
        }
        let top = self.floor_objects().into_iter().find(|(_, c)| *c == u);
        match top {
            Some((id, _)) if self.otyp(id).is_some_and(is_container) => Click::Loot,
            Some(_) => Click::Pickup,
            None => Click::Rest,
        }
    }
}

/// The way of a sloppy click, without floating point.
// C: cmd.c domouseaction
fn toward(x: i32, y: i32) -> Option<Direction> {
    let (x, y) = if x > 2 * y.abs() {
        (1, 0)
    } else if y > 2 * x.abs() {
        (0, 1)
    } else if x < -2 * y.abs() {
        (-1, 0)
    } else if y < -2 * x.abs() {
        (0, -1)
    } else {
        (x.signum(), y.signum())
    };
    direction(x, y)
}

fn direction(x: i32, y: i32) -> Option<Direction> {
    use Direction as D;
    match (x, y) {
        (0, -1) => Some(D::North),
        (0, 1) => Some(D::South),
        (1, 0) => Some(D::East),
        (-1, 0) => Some(D::West),
        (1, -1) => Some(D::NorthEast),
        (-1, -1) => Some(D::NorthWest),
        (1, 1) => Some(D::SouthEast),
        (-1, 1) => Some(D::SouthWest),
        _ => None,
    }
}
