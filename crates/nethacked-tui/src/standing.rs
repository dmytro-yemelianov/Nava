//! The permanent inventory window of the terminal (C `win/tty/wintty.c`, `perm_invent`):
//! under the game, else at its right, else refused.

use crate::app::{more_before_question, read_key, App};
use crate::more::show_messages;
use crossterm::{cursor::MoveTo, queue, style::Print};
use nethacked_agent::{AgentSession, Standing};
use std::io::{self, Write};

/// The map's rows and columns, and the least width of the window at the right.
const MAP_ROWS: u16 = nethacked_sim::ROWNO as u16;
const MAP_COLS: u16 = nethacked_sim::COLNO as u16;
const RIGHT_COLS: u16 = 48;
/// C `tty_perminv_minrow`, and the rows asked for what is in use.
const BELOW_ROWS: u16 = 28;
const IN_USE_ROWS: u16 = 10;

/// Where the window stands: the left top corner and the size.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Place {
    x: u16,
    y: u16,
    width: u16,
    height: u16,
}

/// Under the game or at its right; `None` when neither has the room.
// C: wintty.c assesstty
pub(crate) fn place(session: &AgentSession, (cols, rows): (u16, u16)) -> Option<Place> {
    let mode = session.world().options.screen.pack_window()?;
    let status = u16::from(session.world().options.screen.statuslines);
    let least = match (mode & 8 != 0, mode & 2 != 0) {
        (true, _) => IN_USE_ROWS,
        (false, gold) => BELOW_ROWS + u16::from(gold),
    };
    let below = 1 + MAP_ROWS + status;
    if rows >= below + least {
        return Some(Place {
            x: 0,
            y: below,
            width: cols,
            height: least,
        });
    }
    // decided: C takes this side at any height and panics on a short one: what does not fit
    // is reached with `|`
    (cols >= MAP_COLS + 1 + RIGHT_COLS && rows >= 1 + MAP_ROWS + status).then(|| Place {
        x: MAP_COLS + 1,
        y: 1,
        width: cols - MAP_COLS - 1,
        height: rows - 1,
    })
}

/// A window that finds no room is refused, with C's lines.
// C: wintty.c ttyinv_create_window
pub(crate) fn check_room(
    stdout: &mut impl Write,
    app: &mut App,
    size: (u16, u16),
) -> io::Result<()> {
    if app.session.standing().is_none() || place(&app.session, size).is_some() {
        return Ok(());
    }
    let status = u16::from(app.session.world().options.screen.statuslines);
    let needs = format!(
        "{}x{}, or {}x{}",
        BELOW_ROWS + 1 + MAP_ROWS + status,
        MAP_COLS + 1,
        1 + MAP_ROWS + status,
        RIGHT_COLS + MAP_COLS + 1
    );
    // C: the refusal is two plines: a line still unread goes behind --More-- first
    if let Some(top) = more_before_question(app) {
        crate::app::draw(stdout, app, &top)?;
        read_key(stdout)?;
    }
    let lines = app
        .session
        .refuse_standing(&needs, &format!("{}x{}", size.1, size.0));
    show_messages(stdout, app, &lines)
}

/// The rows of the window, borders and all.
// C: wintty.c tty_invent_box_glyph_init, ttyinv_populate_slot
pub(crate) fn rows(standing: &Standing, width: u16, height: u16) -> Vec<String> {
    let width = usize::from(width);
    let inner = usize::from(height.saturating_sub(2)).max(1);
    let one = standing.side.is_none() && standing.slots.len() <= inner;
    let side = standing.side.unwrap_or(inner);
    let middle = if one { width - 1 } else { width.div_ceil(2) };
    let shown = inner.min(side);
    let pages = side.div_ceil(shown);
    let from = standing.page % pages * shown;
    let cell = |i: usize, wide: usize| {
        let text = standing.slots.get(i).map_or("", String::as_str);
        let cut: String = text.chars().take(wide).collect();
        format!("{cut:<wide$}")
    };
    let rule = |a: usize, b: usize| "-".repeat(a) + if one { "" } else { "-" } + &"-".repeat(b);
    let (left, right) = (
        middle.saturating_sub(1),
        width.saturating_sub(middle + 2 - usize::from(one)),
    );
    let edge = format!("-{}-", rule(left, right));
    let mut out = vec![edge.clone()];
    out.extend((from..from + shown).map(|row| {
        let first = cell(row.min(side - 1), left);
        let first = if row < side { first } else { " ".repeat(left) };
        match one {
            true => format!("|{first}|"),
            false => {
                let second = if row < side {
                    cell(side + row, right)
                } else {
                    " ".repeat(right)
                };
                format!("|{first}|{second}|")
            }
        }
    }));
    out.push(edge);
    out
}

/// Draw the window of `session`, if it has one and there is room.
pub(crate) fn draw(
    stdout: &mut impl Write,
    session: &AgentSession,
    size: (u16, u16),
) -> io::Result<()> {
    let (Some(standing), Some(at)) = (session.standing(), place(session, size)) else {
        return Ok(());
    };
    for (i, row) in (0..).zip(rows(&standing, at.width, at.height)) {
        queue!(stdout, MoveTo(at.x, at.y + i), Print(row))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session() -> AgentSession {
        let mut s = AgentSession::new(1).unwrap();
        s.set_option("perm_invent");
        s.set_option("perminv_mode:all");
        s
    }

    // C: wintty.c alternatives: under the game first, then at its right
    #[test]
    fn the_window_stands_under_the_game_or_at_its_right() {
        let s = session();
        assert_eq!(place(&s, (80, 52)).map(|p| (p.x, p.y)), Some((0, 24)));
        assert_eq!(place(&s, (129, 24)).map(|p| (p.x, p.y)), Some((81, 1)));
        assert_eq!(place(&s, (128, 51)), None);
    }

    #[test]
    fn two_sides_in_a_box_and_a_scroll_for_what_does_not_fit() {
        let mut standing = session().standing().expect("no window");
        standing.slots[0] = "a - first".into();
        standing.slots[13] = "n - fourteenth".into();
        let drawn = rows(&standing, 48, 15);
        assert_eq!(drawn.len(), 15);
        assert!(
            drawn.iter().all(|row| row.chars().count() == 48),
            "{drawn:?}"
        );
        assert!(drawn[1].starts_with("|a - first"), "{drawn:?}");
        standing.page = 1;
        assert!(rows(&standing, 48, 15)[1].starts_with("|n - fourteenth"));
    }
}
