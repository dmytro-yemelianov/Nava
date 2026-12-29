//! The lines of a step on the top line: `--More--`, where an escape drops the
//! rest, and `^P` (C win/tty/topl.c).

use crate::app::{draw, read_key, App};
use crate::modals::show_page;
use crate::prompts::key_char;
use crate::render::top_width;
use crossterm::event::KeyCode;
use nethacked_agent::GameObservation;
use std::io::{self, Write};

/// A step's lines and windows in C's order: the lines said before a window
/// wait at `--More--`, then it opens (C tty `display_nhwindow`).
pub(crate) fn show_step(
    stdout: &mut impl Write,
    app: &mut App,
    messages: &[String],
    observation: &GameObservation,
) -> io::Result<()> {
    let more = app.session.more_label();
    let (mut from, mut stopped) = (0, false);
    for (i, page) in observation.pages.iter().enumerate() {
        let to = observation.page_after.get(i).map_or(from, |&n| n);
        show_lines(stdout, app, &messages[from..to], &mut stopped)?;
        if !app.message.is_empty() {
            let waiting = format!("{} {more}", app.message);
            draw(stdout, app, &waiting)?;
            read_key(stdout)?;
            app.message.clear();
        }
        show_page(stdout, page, &more)?;
        // C: wintty.c tty_nhgetch: the key that closed the window cleared WIN_STOP
        stopped = false;
        from = to;
    }
    show_lines(stdout, app, &messages[from..], &mut stopped)
}

/// Show a step's lines as top-line pages; a page that ends in `--More--` waits
/// for a key, the last page stays on the top line.
pub(crate) fn show_messages(
    stdout: &mut impl Write,
    app: &mut App,
    lines: &[String],
) -> io::Result<()> {
    show_lines(stdout, app, lines, &mut false)
}

/// [`show_messages`]; `stopped`: an escape at `--More--` came before, and
/// only what an urgent line brings back is shown.
// C: win/tty/topl.c more, update_topl (WIN_STOP)
fn show_lines(
    stdout: &mut impl Write,
    app: &mut App,
    lines: &[String],
    stopped: &mut bool,
) -> io::Result<()> {
    let mut pages = app.session.pack_shown(lines, top_width());
    if *stopped {
        pages = app.session.after_escape(&pages);
    }
    app.message.clear();
    let mut i = 0;
    while let Some(page) = pages.get(i) {
        i += 1;
        if i == pages.len() {
            app.message = page.clone();
            break;
        }
        draw(stdout, app, page)?;
        if read_key(stdout)?.code == KeyCode::Esc {
            *stopped = true;
            (pages, i) = (app.session.after_escape(&pages[i..]), 0);
        }
    }
    Ok(())
}

/// C tty `^P` (`msg_window` single): each `^P` shows the next older line.
pub(crate) fn show_prev_messages(stdout: &mut impl Write, app: &mut App) -> io::Result<()> {
    let lines = app.session.messages();
    for line in lines.iter().rev() {
        draw(stdout, app, line)?;
        if key_char(read_key(stdout)?) != Some('\x10') {
            break;
        }
    }
    Ok(())
}
