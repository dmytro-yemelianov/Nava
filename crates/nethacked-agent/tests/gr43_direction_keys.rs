//! GR43-14: at "In what direction?" the run and rush keys name a way too.

use nethacked_agent::direction_for_key;
use nethacked_types::Direction;

// C: cmd.c getdir (movecmd MV_ANY), reset_commands
#[test]
fn run_and_rush_keys_are_ways() {
    assert_eq!(direction_for_key('H'), Some(Direction::West));
    assert_eq!(direction_for_key('\x0c'), Some(Direction::East));
    assert_eq!(direction_for_key('\n'), Some(Direction::South));
    assert_eq!(direction_for_key('\r'), None);
    assert_eq!(direction_for_key('J'), Some(Direction::South));
}
