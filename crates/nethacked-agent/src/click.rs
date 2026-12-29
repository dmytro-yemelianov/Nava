//! A click or a tap on a square of the map, as a command with what it names.

use nethacked_sim::click::Click;
use nethacked_types::Coord;

use crate::command::{Answer, Command};
use crate::session::AgentSession;

impl AgentSession {
    /// The command of a click on the square `at`, and the answers the click already gives.
    // C: cmd.c click_to_cmd, domouseaction
    pub fn click_command(&mut self, at: Coord) -> (Command, Vec<Answer>) {
        self.end_count_mode();
        // decided: C's `dokick` and `doopen` ask the way after the click: the click names it
        let way = |cmd, dir| (cmd, vec![Answer::Direction(dir)]);
        let command = match self.world_mut().domouseaction(at) {
            // C queues `dotravel_target`, which asks nothing and says no prompt
            Click::Travel => Command::Retravel,
            Click::Kick(dir) => return way(Command::Kick, dir),
            Click::Open(dir) => return way(Command::Open, dir),
            Click::Quaff => Command::Quaff,
            Click::Sit => Command::Sit,
            Click::Up => Command::Up,
            Click::Down => Command::Down,
            Click::Loot => Command::Loot,
            Click::Pickup => Command::Pickup,
            Click::Rest => Command::Wait,
            Click::Search => Command::Search,
            Click::Walk(dir) => Command::Move(dir),
        };
        (command, Vec::new())
    }
}
