//! The keys under `number_pad` at a question of a way or a square. The arrows are the
//! terminal's own and walk as they did.

use crate::app::App;
use crate::prompts::{key_char, PromptStep};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use nethacked_agent::{direction_for_key, Answer, PadKey, Prompt, PromptKind};

/// A typed character at a question of a way: only the key as translated names one, any
/// other is told by itself. `None`: not such a press.
// C: cmd.c getdir (movecmd goes by the bindings, the rest by the raw key)
pub(crate) fn direction_step(app: &mut App, prompt: &Prompt, key: KeyEvent) -> Option<PromptStep> {
    if prompt.kind != PromptKind::Direction || !matches!(key.code, KeyCode::Char(_)) {
        return None;
    }
    let c = key_char(key)?;
    let way = match app.session.pad_key(c, false) {
        PadKey::Key(to) => direction_for_key(to),
        PadKey::Taken | PadKey::Unbound => None,
    };
    Some(PromptStep::Answer(match way {
        Some(dir) => Answer::Direction(dir),
        None if c == ' ' => Answer::Cancel,
        None => Answer::Text(c.into()),
    }))
}

/// A press at the question of a square, as the default map has it.
pub(crate) fn way_key(app: &mut App, prompt: &Prompt, key: KeyEvent) -> KeyEvent {
    if prompt.kind != PromptKind::Position || !matches!(key.code, KeyCode::Char(_)) {
        return key;
    }
    let Some(c) = key_char(key) else {
        return key;
    };
    match app.session.pad_key(c, false) {
        PadKey::Key(to) if to != c => KeyEvent::new(KeyCode::Char(to), KeyModifiers::NONE),
        PadKey::Key(_) => key,
        PadKey::Taken | PadKey::Unbound => KeyEvent::new(KeyCode::Null, KeyModifiers::NONE),
    }
}
