//! The time of a reply and the size of its JSON, printed for the report:
//! `cargo test --release -p nethacked-mcp --test all timing -- --ignored --nocapture`.

use std::time::{Duration, Instant};

use nethacked_mcp::Seat;

use crate::support::seat;

/// Few enough that the kitten has not yet eaten the crowd.
const CALLS: u32 = 10;
const ROOMS: u32 = 20;

/// The mean over fresh seats; the size is that of the first reply.
fn measure(name: &str, room: fn() -> Seat) {
    let mut spent = Duration::ZERO;
    let (mut json, mut things) = (0, 0);
    for _ in 0..ROOMS {
        let mut s = room();
        for call in 0..CALLS {
            let start = Instant::now();
            let turn = s.command("search", None, true, &[]);
            let text = serde_json::to_string(&turn).unwrap();
            spent += start.elapsed();
            assert!(turn.ask.is_none() && turn.end.is_none(), "{turn:?}");
            if call == 0 {
                (json, things) = (text.len(), turn.state.things.len());
            }
        }
    }
    let each = spent / (ROOMS * CALLS);
    println!("{name}: {each:?} a command, {json} bytes, {things} things");
}

/// A sleeping newt on every square around the hero that takes one.
fn crowded() -> Seat {
    let mut s = seat(r#"{"level":30,"hp":500}"#);
    for (dx, dy) in (-6..=6).flat_map(|dx| (-4..=4).map(move |dy| (dx, dy))) {
        let newt =
            format!(r#"{{"monsters":[{{"name":"newt","dx":{dx},"dy":{dy},"sleeping":true}}]}}"#);
        // a wall or the hero's own square takes none
        let _ = s.session_mut().stage(&newt);
    }
    s
}

#[test]
#[ignore = "a measure, not a check"]
fn timing_of_a_command() {
    measure("open", || seat(""));
    measure("crowded", crowded);
}
