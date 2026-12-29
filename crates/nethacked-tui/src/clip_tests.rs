//! GR43-2: three status lines on 24 rows clip the map and scroll it.

use crate::clip::Clip;
use crate::render::{render_at, NO_MARKS};
use nethacked_agent::AgentSession;
use nethacked_sim::Coord;
use std::cell::Cell;

/// The clip after each row in turn, on 80x24 with three status lines.
fn tops(rows: &[usize]) -> Vec<usize> {
    let mut clip = Clip::default();
    rows.iter()
        .map(|&y| clip.around(24, 3, y).expect("clipped").0)
        .collect()
}

#[test]
fn the_map_scrolls_at_two_rows_from_the_edge_as_cs_does() {
    assert_eq!(tops(&[20, 10, 3, 2, 18, 19]), [1, 1, 1, 0, 0, 1]);
    assert_eq!(Clip::default().around(25, 3, 20), None);
    assert_eq!(Clip::default().around(24, 2, 20), None);
}

/// What is printed, by screen row, with the cursor on map row `y`.
fn drawn(session: &AgentSession, clip: &Cell<Clip>, y: usize) -> String {
    let cursor = Some(Coord::new_unchecked(5, y));
    let mut out = Vec::new();
    render_at(&mut out, session, clip, "", 1, (cursor, NO_MARKS), (80, 24)).unwrap();
    String::from_utf8(out).unwrap()
}

/// Whether the reversed square of the cursor is on screen row `row` (from 0).
fn cursor_on_row(out: &str, row: u16) -> bool {
    // the text after the move to that row, up to the next move
    let goto = format!("\x1b[{};1H", row + 1);
    let Some((_, after)) = out.split_once(&goto) else {
        return false;
    };
    let line = after.split(";1H").next().unwrap_or_default();
    line.contains("\x1b[7m")
}

#[test]
fn a_cursor_on_the_last_map_row_is_not_under_the_status() {
    let mut session = AgentSession::new(1).unwrap();
    session.world_mut().options.screen.statuslines = 3;
    let clip = Cell::default();
    let out = drawn(&session, &clip, 20);
    assert!(cursor_on_row(&out, 20), "{out:?}");
    // and back up: the map stands at its top again
    assert!(cursor_on_row(&drawn(&session, &clip, 2), 3));
}
