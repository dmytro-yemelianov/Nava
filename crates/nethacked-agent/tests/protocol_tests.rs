//! Hardening tests of the session's text actions.

use nethacked_agent::commands::parse_direction;
use nethacked_agent::{ActionArgs, AgentSession, GameObservation};
use nethacked_sim::{ActionAst, Direction};

/// One `step` by name, with the hero's square for the directed actions.
fn step(
    s: &mut AgentSession,
    name: &str,
    direction: Option<&str>,
) -> Result<GameObservation, String> {
    let args = ActionArgs {
        direction: direction.map(Into::into),
        player: s.player_coord(),
        ..ActionArgs::default()
    };
    s.step_named(name, &args)
}

#[test]
fn inspect_tile_out_of_bounds_is_error_not_panic() {
    let session = AgentSession::new(42).unwrap();
    assert!(session.inspect_tile(1000, 0).is_err());
    assert!(session.inspect_tile(0, 21).is_err());
    assert!(session.inspect_tile(5, 5).is_ok());
}

#[test]
fn parse_direction_covers_eight_ways() {
    assert_eq!(parse_direction("northeast"), Some(Direction::NorthEast));
    assert_eq!(parse_direction("b"), Some(Direction::SouthWest));
    assert_eq!(parse_direction("up"), None);
}

#[test]
fn a_kick_off_map_is_refused() {
    let mut world = nethacked_sim::SimulationWorld::new_with_seed(42);
    let pid = world.player_id;
    world.arena.actors.get_mut(pid).unwrap().coord = nethacked_sim::Coord::new(79, 20).unwrap();
    let mut s = AgentSession::new_with_world(world).unwrap();
    assert!(step(&mut s, "kick_east", None).is_err());
}

#[test]
fn an_unknown_action_is_refused_and_a_direction_name_steps() {
    let mut s = AgentSession::new(42).unwrap();
    assert!(step(&mut s, "dance", None).is_err());
    assert!(step(&mut s, "northeast", None).is_ok());
    assert!(step(&mut s, "move_north", None).is_ok());
}

#[test]
fn quiver_takes_a_carried_index_over_the_text_apis() {
    // C wield.c dowieldquiver (`Q`) readies the carried object the player
    // names; the text APIs name it by index, as every other M3 action does.
    let dagger = |s: &AgentSession| {
        let w = s.world();
        w.arena.items_carried_by(w.player_id)[1]
    };
    let mut s = AgentSession::new(42).unwrap();
    let one = ActionArgs {
        index: Some(1),
        ..ActionArgs::default()
    };
    s.step_named("quiver", &one).unwrap();
    let events = s.get_observation().last_events;
    let said = nethacked_agent::step_messages(&events, s.world().player_id, s.world().locale);
    let said = said.join(" ");
    assert!(said.contains("+0 dagger (at the ready)."), "{said}");
    assert_eq!(s.world().uquiver(), Some(dagger(&s)));
    // quivercount by index too; an index past the pack is refused.
    let args = ActionArgs {
        index: Some(1),
        text: Some("1".into()),
        ..ActionArgs::default()
    };
    let count = ActionAst::QuiverCount {
        item: dagger(&s),
        count: 1,
    };
    assert_eq!(s.parse_named("quivercount", &args), Ok(count));
    let far = ActionArgs {
        index: Some(99),
        ..ActionArgs::default()
    };
    let err = s.parse_named("quiver", &far).unwrap_err();
    assert_eq!(err, "quiver: no carried item at index 99");
}

#[test]
fn cast_accepts_a_diagonal_and_rejects_garbage() {
    let mut s = AgentSession::new(42).unwrap();
    assert!(step(&mut s, "cast", Some("northwest")).is_ok());
    assert!(step(&mut s, "cast", Some("sideways")).is_err());
}
