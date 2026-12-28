//! GR39-15: the blast of a wand of digging broken over a hole is not drawn on the level
//! she falls to.

use nethacked_agent::{AgentSession, Answer, Command, Reply};
use nethacked_core::Direction;
use nethacked_sim::events::GameEvent;

/// Breaks a wand of digging with 8 charges, and says yes to the question of it.
fn broken(seed: u64) -> (AgentSession, Vec<GameEvent>) {
    let mut s = AgentSession::new(seed).unwrap();
    s.set_dev(true);
    s.stage(r#"{"items":[{"name":"wand of digging","spe":8}],"hp":900}"#)
        .unwrap();
    let wand = s.inventory().last().unwrap().letter;
    // off the stairs she starts on, where nothing can be dug
    let start = s.world().hero_coord();
    for dir in [
        Direction::West,
        Direction::East,
        Direction::North,
        Direction::South,
    ] {
        if s.world().hero_coord() == start {
            s.command(Command::Move(dir), &[]);
        }
    }
    let apply = s.command(Command::Apply, &[Answer::Item(wand)]);
    let Reply::Done { .. } = apply else {
        panic!("{apply:?}");
    };
    assert!(s.pending_question().is_some(), "really break it?");
    match s.command(Command::Answer, &[Answer::YesNo('y')]) {
        Reply::Done { events, .. } => (s, events),
        reply => panic!("{reply:?}"),
    }
}

// C: apply.c do_break_wand; explode.c explode (`tmp_at(DISP_END)`)
#[test]
fn the_blast_stays_on_the_level_she_left() {
    let fell = |e: &GameEvent| matches!(e, GameEvent::LevelChanged { .. });
    let drawn = |e: &GameEvent| matches!(e, GameEvent::ExplosionDrawn { .. });
    let (s, events) = (1..40)
        .map(broken)
        .find(|(_, events)| events.iter().any(fell))
        .expect("one of the seeds opens a hole");
    assert!(events.iter().any(drawn), "{events:?}");
    assert!(s.effects().is_empty(), "{:?}", events);
}
