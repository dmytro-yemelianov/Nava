//! The options of C that change the map and the messages: `color`, `dark_room`,
//! `hilite_pile`, `lit_corridor`, `showdamage`.

use nethacked_agent::AgentSession;
use nethacked_data::ItemKindId as K;
use nethacked_types::Direction;

fn session(statements: &[&str]) -> AgentSession {
    let mut s = AgentSession::new(7).expect("a game");
    for text in statements {
        let set = s.world_mut().set_option(text);
        assert!(set.accepted, "{text}: {set:?}");
    }
    s
}

#[test]
fn color_off_draws_the_map_in_no_colour() {
    let colours = |s: &AgentSession| {
        let cells = s.drawn_screen().rows.into_iter().flatten();
        cells.filter(|c| c.color != 8).count()
    };
    assert!(colours(&session(&[])) > 0);
    assert_eq!(colours(&session(&["!color"])), 0);
}

#[test]
fn hilite_pile_marks_the_top_of_a_pile() {
    for (statement, marked) in [("!hilite_pile", false), ("hilite_pile", true)] {
        let mut s = session(&[statement]);
        let here = s.world().arena.actors[s.world().player_id].coord;
        let at = here.step(Direction::East).expect("on the map");
        for _ in 0..2 {
            s.world_mut().mksobj_at(K::ROCK, at, false, false);
            s.world_mut().mksobj_at(K::APPLE, at, false, false);
        }
        assert_eq!(s.drawn_screen().rows[at.y][at.x].pet, marked, "{statement}");
    }
}
