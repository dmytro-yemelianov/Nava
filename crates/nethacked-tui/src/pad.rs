//! The keys under `number_pad`. The arrows are the terminal's own and walk as they did.

use crate::app::App;
use crate::prompts::key_char;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use nethacked_agent::{PadKey, Prompt, PromptKind};

/// The key of the default map for the press that reads as `c`; `None`: nothing to do.
pub(crate) fn typed(app: &mut App, key: KeyEvent, c: char, command: bool) -> Option<char> {
    if !matches!(key.code, KeyCode::Char(_)) {
        return Some(c);
    }
    match app.session.pad_key(c, command) {
        PadKey::Key(c) => Some(c),
        PadKey::Taken | PadKey::Unbound => None,
    }
}

/// A press at the question of a way or a square, as the default map has it.
pub(crate) fn way_key(app: &mut App, prompt: &Prompt, key: KeyEvent) -> KeyEvent {
    if !matches!(prompt.kind, PromptKind::Direction | PromptKind::Position) {
        return key;
    }
    let Some(c) = key_char(key) else {
        return key;
    };
    match typed(app, key, c, false) {
        Some(to) if to != c => KeyEvent::new(KeyCode::Char(to), KeyModifiers::NONE),
        Some(_) => key,
        None => KeyEvent::new(KeyCode::Null, KeyModifiers::NONE),
    }
}
