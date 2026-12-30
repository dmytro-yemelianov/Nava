use nethacked_mcp::{Outcome, Turn};

use crate::support::{answer, asked, run, said, seat};

/// Says no to each question of the end; the turns of the windows are kept.
fn finish(s: &mut nethacked_mcp::Seat, mut turn: Turn) -> Turn {
    for _ in 0..8 {
        if turn.outcome != Outcome::Ask {
            break;
        }
        turn = answer(s, "n");
    }
    turn
}

#[test]
fn a_death_asks_its_questions_and_ends() {
    let mut s = seat(r#"{"intrinsics":[{"prop":"Strangled","timeout":1}]}"#);
    let turn = s.command("wait", None, true, &[]);
    assert!(said(&turn).contains("suffocate"), "{turn:?}");
    assert!(asked(&turn).contains("possessions identified"));
    assert!(turn.end.is_none());
    // the game is over before its questions are answered
    assert_eq!(run(&mut s, "search").outcome, Outcome::Refused);
    let turn = answer(&mut s, "y");
    assert!(!turn.windows.is_empty(), "the pack is shown");
    let turn = finish(&mut s, turn);
    assert_eq!(turn.outcome, Outcome::Ended);
    let end = turn.end.expect("the end");
    assert!(end.how.contains("strangulation"), "{end:?}");
    assert!(end.lines.iter().any(|l| l.contains("Farvel")), "{end:?}");
    let after = run(&mut s, "search");
    assert_eq!(after.outcome, Outcome::Refused);
    assert_eq!(answer(&mut s, "y").outcome, Outcome::Refused);
    let seen = s.observe();
    assert_eq!(seen.outcome, Outcome::Ended);
    assert_eq!(seen.end, Some(end));
    assert!(s.summary().is_some());
}

#[test]
fn quit_ends_the_game_and_q_stops_the_disclosure() {
    let mut s = seat("");
    let turn = run(&mut s, "quit");
    asked(&turn);
    let turn = answer(&mut s, "y");
    asked(&turn);
    let turn = answer(&mut s, "q");
    let turn = match turn.outcome {
        Outcome::Ask => finish(&mut s, turn),
        _ => turn,
    };
    assert_eq!(turn.outcome, Outcome::Ended);
    let end = turn.end.unwrap();
    assert!(end.how.contains("quit"), "{end:?}");
    assert!(!end.lines.iter().any(|l| l.contains("REST")), "{end:?}");
}
