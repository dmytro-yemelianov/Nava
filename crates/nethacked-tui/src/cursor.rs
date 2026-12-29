//! The `Position` prompt's cursor: the terminal gives its keys to the one cursor of the agent
//! and draws what comes back.

use crate::app::{ask_answer, read_key, App};
use crate::modals::show_page;
use crate::more::show_messages;
use crate::prompts::key_char;
use crate::render::render_marked;
use crossterm::event::{KeyCode, KeyEvent};
use nethacked_agent::{Answer, GetposCursor, Prompt};
use std::io::{self, Stdout};

/// The byte the cursor reads for a key press; `None` for a key that C has not.
pub(crate) fn cursor_key(key: KeyEvent) -> Option<char> {
    match key.code {
        KeyCode::Esc => Some('\x1b'),
        KeyCode::Enter => Some('\r'),
        _ => key_char(key),
    }
}

/// C `getpos` of a command's prompt.
pub(crate) fn ask_position(
    stdout: &mut Stdout,
    app: &mut App,
    prompt: &Prompt,
) -> io::Result<Answer> {
    let mut cursor = GetposCursor::open(&mut app.session, &prompt.id, &prompt.text);
    let mut top = app.session.cursor_line(&prompt.text);
    if let Some(tip) = app.session.cursor_tip(&prompt.id, &prompt.text) {
        show_page(stdout, &tip.window, &app.session.more_label())?;
        top = tip.line;
    }
    loop {
        let at = Some(cursor.at());
        let marked = (at, cursor.marks());
        render_marked(stdout, &app.session, &app.clip, &top, app.seed, marked)?;
        let event = read_key(stdout)?;
        let Some(key) = cursor_key(event) else {
            continue;
        };
        // the arrows walk under any `number_pad`
        let typed = matches!(event.code, KeyCode::Char(_));
        let mut step = cursor.press(&mut app.session, key, typed);
        if let Some(menu) = &step.menu {
            let answer = ask_answer(stdout, app, menu)?;
            step = cursor.menu_picked(&mut app.session, &answer);
        }
        if let Some(page) = &step.page {
            show_page(stdout, page, &app.session.more_label())?;
        }
        if let Some(lines) = &step.top {
            show_messages(stdout, app, lines)?;
            top = std::mem::take(&mut app.message);
        }
        if let Some(answer) = step.end {
            return Ok(answer);
        }
    }
}
