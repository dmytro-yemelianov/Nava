//! The keys under `number_pad` at a question of a way. The arrows are the
//! terminal's own and walk as they did.

use crate::app::App;
use crate::prompts::{key_char, PromptStep};
use crossterm::event::{KeyCode, KeyEvent};
use nethacked_agent::{direction_for_key, Answer, PadKey, Prompt, PromptKind};

/// A typed character or Enter at a question of a way: only the key as translated names
/// one, any other is told by itself. `None`: not such a press.
// C: cmd.c getdir (movecmd goes by the bindings, the rest by the raw key)
pub(crate) fn direction_step(app: &mut App, prompt: &Prompt, key: KeyEvent) -> Option<PromptStep> {
    if prompt.kind != PromptKind::Direction {
        return None;
    }
    let c = match key.code {
        KeyCode::Enter => '\n', // C: the tty gives ^J, which rushes south
        KeyCode::Char(_) => key_char(key)?,
        _ => return None,
    };
    let way = match app.session.pad_key(c, false) {
        PadKey::Key(to) => direction_for_key(to),
        PadKey::Taken | PadKey::Unbound => None,
    };
    Some(PromptStep::Answer(match way {
        Some(dir) => Answer::Direction(dir),
        None if c == ' ' || c == '\n' => Answer::Cancel,
        None => Answer::Text(c.into()),
    }))
}
