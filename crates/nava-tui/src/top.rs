//! The keys at the top level, between commands: what each is (C `cmd.c parse` and `rhack`),
//! and the terminal's own.

use crate::app::{run_command, run_extended, App};
use crate::handbook;
use crate::keys::{key_label, local_key, LocalKey};
use crate::modals::show_help_modal;
use crate::more::show_step;
use crate::prompts::key_char;
use crossterm::event::{KeyCode, KeyEvent};
use nava_agent::{Command, PadKey, Reply};
use nava_i18n::{t, Locale};
use std::io::{self, Stdout};

/// What a key at the top level asks of the terminal; the session has taken the rest.
#[derive(Debug)]
pub(crate) enum TopKey {
    Nothing,
    /// The terminal's own help.
    Help,
    Handbook,
    Local(LocalKey),
    Run(Command),
    /// What the session answered without a command.
    Said(Box<Reply>),
}

pub(crate) fn top_key(app: &mut App, key: KeyEvent) -> TopKey {
    match key.code {
        // the terminal's own keys, which C's help does not list
        KeyCode::F(1) => return TopKey::Help,
        KeyCode::F(2) => return TopKey::Handbook,
        KeyCode::Esc => {
            app.session.escape_key();
            app.message.clear();
            return TopKey::Nothing;
        }
        _ => {}
    }
    // C: unixtty.c setftty leaves ICRNL on, so Enter arrives as `^J`; Backspace is DEL
    // decided: C's tty gets `ESC [ 3 ~` from the Delete key, no command: here it only erases
    // a count
    let c = match key.code {
        KeyCode::Enter => Some('\n'),
        KeyCode::Backspace | KeyCode::Delete => Some('\x7f'),
        _ => key_char(key),
    };
    let Some(c) = c else {
        return TopKey::Nothing;
    };
    app.message.clear();
    if let Some(reply) = app.session.erase_count(c) {
        return TopKey::Said(Box::new(reply));
    }
    if key.code == KeyCode::Delete {
        return TopKey::Nothing;
    }
    // the arrows are the terminal's own and walk under any `number_pad`
    let typed = match key.code {
        KeyCode::Char(_) | KeyCode::Enter | KeyCode::Backspace => app.session.pad_key(c, true),
        _ => PadKey::Key(c),
    };
    let unknown = |app: &mut App| TopKey::Said(Box::new(app.session.unknown_key(&key_label(c))));
    match typed {
        PadKey::Taken => TopKey::Nothing,
        PadKey::Unbound => unknown(app),
        PadKey::Key('\x03') => TopKey::Run(Command::Quit),
        PadKey::Key(' ') => TopKey::Said(Box::new(app.session.space_key())),
        PadKey::Key(to) => match (local_key(to), app.session.command_for_key(to)) {
            (Some(local), _) => TopKey::Local(local),
            (None, Some(cmd)) => TopKey::Run(cmd),
            (None, None) => unknown(app),
        },
    }
}

pub(crate) fn handle_key(stdout: &mut Stdout, app: &mut App, key: KeyEvent) -> io::Result<()> {
    match top_key(app, key) {
        TopKey::Nothing => Ok(()),
        TopKey::Help => show_help_modal(stdout, app),
        TopKey::Handbook => handbook::open(stdout, "", app.session.view().locale()),
        TopKey::Local(local) => run_local(stdout, app, local),
        TopKey::Run(cmd) => run_command(stdout, app, cmd),
        TopKey::Said(reply) => match *reply {
            Reply::Done {
                messages,
                observation,
                ..
            } => show_step(stdout, app, &messages, &observation),
            Reply::Refused { message } => {
                app.message = message;
                Ok(())
            }
            _ => Ok(()),
        },
    }
}

fn run_local(stdout: &mut Stdout, app: &mut App, local: LocalKey) -> io::Result<()> {
    match local {
        LocalKey::Language => toggle_language(app),
        LocalKey::Extended => run_extended(stdout, app)?,
        LocalKey::ToggleExp => {
            let not = if app.session.draws("showexp") {
                "!"
            } else {
                ""
            };
            app.session.set_option(&format!("{not}showexp"));
        }
    }
    Ok(())
}

fn toggle_language(app: &mut App) {
    let new_loc = match app.session.view().locale() {
        Locale::Uk => Locale::En,
        _ => Locale::Uk,
    };
    let _ = app.session.set_locale(new_loc);
    app.message = t("tui.lang_switched", new_loc).into();
}
