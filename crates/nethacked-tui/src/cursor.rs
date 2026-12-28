//! The `Position` prompt's cursor: its keys, and the map it is moved over.

use crate::app::{read_key, App};
use crate::modals::show_page;
use crate::prompts::key_char;
use crate::render::render_marked;
use crossterm::event::{KeyCode, KeyEvent};
use nethacked_agent::{AgentSession, Answer, GetposCursor, Prompt};
use nethacked_data::commands::DIRECTION_KEYS;
use nethacked_sim::{Coord, COLNO, ROWNO};
use std::io::{self, Stdout};

/// What one key press does to the cursor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PosStep {
    Moved(Coord),
    Picked(Coord),
    Cancelled,
}

/// C `getpos`: `hjklyubn` and the arrows move one cell, `HJKLYUBN` eight,
/// `.` `,` `;` `:` pick, `Esc` cancels. The cursor stays on the map.
pub fn position_step(cursor: Coord, key: KeyEvent) -> PosStep {
    if key.code == KeyCode::Esc {
        return PosStep::Cancelled;
    }
    let Some(c) = key_char(key) else {
        return PosStep::Moved(cursor);
    };
    if matches!(c, '.' | ',' | ';' | ':') {
        return PosStep::Picked(cursor);
    }
    match step_of(c) {
        Some((dx, dy, n)) => PosStep::Moved(shifted(cursor, dx * n, dy * n)),
        None => PosStep::Moved(cursor),
    }
}

/// What a key does, the keys of the map's things and of its marks first.
pub(crate) fn cursor_step(
    session: &mut AgentSession,
    keys: &mut GetposCursor,
    at: Coord,
    key: KeyEvent,
) -> PosStep {
    let mut to = at;
    match key_char(key) {
        Some(c) if keys.key(session, c, &mut to) => PosStep::Moved(to),
        _ => position_step(at, key),
    }
}

/// C `getpos` of a command's prompt.
pub(crate) fn ask_position(
    stdout: &mut Stdout,
    app: &mut App,
    prompt: &Prompt,
) -> io::Result<Answer> {
    let start = app.session.cursor_start(&prompt.id);
    let mut text = prompt.text.clone();
    if let Some(tip) = app.session.cursor_tip(&prompt.id, &text) {
        show_page(stdout, &tip.window, &app.session.more_label())?;
        text = tip.line;
    }
    let picked = pick_position(stdout, app, &text, start)?;
    Ok(picked.map_or(Answer::Cancel, Answer::Position))
}

/// C `getpos`: a cursor on the map from `cursor`; `None` for an escape.
fn pick_position(
    stdout: &mut Stdout,
    app: &mut App,
    text: &str,
    mut cursor: Coord,
) -> io::Result<Option<Coord>> {
    // C getpos: `autodescribe` puts the square's line where the question stood
    let mut top = text.to_string();
    let mut keys = GetposCursor::open(&mut app.session);
    loop {
        let marks = keys.marks();
        render_marked(stdout, &app.session, &top, app.seed, Some(cursor), marks)?;
        let key = read_key(stdout)?;
        match cursor_step(&mut app.session, &mut keys, cursor, key) {
            PosStep::Moved(to) if to != cursor => {
                cursor = to;
                top = app.session.farlook(to);
            }
            PosStep::Moved(_) => {}
            PosStep::Picked(at) => return Ok(Some(at)),
            PosStep::Cancelled => return Ok(None),
        }
    }
}

/// Direction and distance of a movement key (`DIRECTION_KEYS`, planar only).
fn step_of(c: char) -> Option<(i32, i32, i32)> {
    let n = if c.is_ascii_uppercase() { 8 } else { 1 };
    let lower = c.to_ascii_lowercase();
    let (_, dir) = DIRECTION_KEYS.iter().find(|(key, _)| *key == lower)?;
    let (dx, dy) = dir.delta();
    (dx != 0 || dy != 0).then_some((dx as i32, dy as i32, n))
}

fn shifted(at: Coord, dx: i32, dy: i32) -> Coord {
    let x = (at.x as i32 + dx).clamp(0, COLNO as i32 - 1) as usize;
    let y = (at.y as i32 + dy).clamp(0, ROWNO as i32 - 1) as usize;
    Coord::new_unchecked(x, y)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::KeyModifiers;

    fn k(c: char) -> KeyEvent {
        KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE)
    }
    fn at(x: usize, y: usize) -> Coord {
        Coord::new_unchecked(x, y)
    }

    #[test]
    fn cursor_stays_on_the_map() {
        assert_eq!(position_step(at(0, 5), k('h')), PosStep::Moved(at(0, 5)));
        assert_eq!(position_step(at(10, 5), k('L')), PosStep::Moved(at(18, 5)));
        assert_eq!(
            position_step(at(75, 5), k('L')),
            PosStep::Moved(at(COLNO - 1, 5))
        );
        assert_eq!(position_step(at(3, 2), k('K')), PosStep::Moved(at(3, 0)));
    }

    #[test]
    fn cursor_pick_and_cancel() {
        assert_eq!(position_step(at(4, 4), k('.')), PosStep::Picked(at(4, 4)));
        let esc = KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE);
        assert_eq!(position_step(at(4, 4), esc), PosStep::Cancelled);
    }
}
