//! A yes-or-no question (C win/tty/topl.c tty_yn_function): its line, what a
//! key answers, the line `^P` keeps, and with `query_menu` its menu (C cmd.c
//! yn_function_menu). The prompt stays `YesNo`; a frontend that shows the
//! menu answers it with the picked row's key, and with the default when
//! nothing is picked.

use nethacked_i18n::Messages;

use crate::command::{Answer, MenuItem, Prompt, PromptKind};
use crate::session::AgentSession;

/// C `ynchars`, `ynqchars`, `ynaqchars`, `rightleftchars`, `hidespinchars`.
const MENUABLE: [&str; 5] = ["yn", "ynq", "ynaq", "rl", "hsq"];

/// The question as the top line has it: the choices, then the default.
// C: win/tty/topl.c tty_yn_function
pub fn yn_line(query: &str, choices: &str, default: Option<char>) -> String {
    match (choices.is_empty(), default) {
        (true, _) => format!("{query} "),
        (false, None) => format!("{query} [{choices}] "),
        (false, Some(d)) => format!("{query} [{choices}] ({d}) "),
    }
}

/// What `key` answers to a question of `choices`; `None`: the key is refused.
/// Escape is `\x1b`. With no choices any key answers, its case kept.
// C: win/tty/topl.c tty_yn_function
pub fn yn_key(choices: &str, default: Option<char>, key: char) -> Option<Answer> {
    if choices.is_empty() {
        return Some(match key {
            '\x1b' => Answer::Cancel,
            key => Answer::YesNo(key),
        });
    }
    let upper = choices.chars().any(|c| c.is_ascii_uppercase());
    let key = if upper { key } else { key.to_ascii_lowercase() };
    let or_default = || default.map_or(Answer::Cancel, Answer::YesNo);
    match key {
        '\x1b' => Some(
            match ['q', 'n'].into_iter().find(|c| choices.contains(*c)) {
                Some(c) => Answer::YesNo(c),
                None => or_default(),
            },
        ),
        // C quitchars
        ' ' | '\r' | '\n' => Some(or_default()),
        key => choices.contains(key).then_some(Answer::YesNo(key)),
    }
}

impl AgentSession {
    /// What `^P` keeps of the answered `prompt`: the question with its choices
    /// and the answer, or the question and the typed line.
    // C: win/tty/topl.c tty_yn_function, win/tty/getline.c hooked_tty_getlin,
    // cmd.c yn_function_menu
    pub(crate) fn answered_line(&self, prompt: &Prompt, answer: &Answer) -> Option<String> {
        let text = &prompt.text;
        match (&prompt.kind, answer) {
            (PromptKind::YesNo { choices, default }, Answer::YesNo(key)) => {
                let key = key_text(*key);
                Some(match self.yn_menu(prompt) {
                    Some(_) => format!("{text} {key}"),
                    None => format!("{}{key}", yn_line(text, choices, *default)),
                })
            }
            (PromptKind::Text, Answer::Text(typed)) => Some(format!("{text} {typed}")),
            _ => None,
        }
    }

    /// The rows of the menu that stands for `prompt`, the default ticked;
    /// `None` when the question is a line.
    // C: cmd.c yn_menuable_resp, yn_function_menu
    pub fn yn_menu(&self, prompt: &Prompt) -> Option<Vec<MenuItem>> {
        let w = self.world();
        let PromptKind::YesNo { choices, default } = &prompt.kind else {
            return None;
        };
        if !w.options.screen.query_menu || !MENUABLE.contains(&choices.as_str()) {
            return None;
        }
        let row = |key: char| {
            let text = Messages::yn_row(choices, key, w.locale);
            MenuItem {
                text: text.to_string(),
                keys: key.to_string(),
                preselected: *default == Some(key),
                style: w.options.menu_coloring(text),
                ..MenuItem::default()
            }
        };
        Some(choices.chars().map(row).collect())
    }
}

/// C `key2txt`.
fn key_text(key: char) -> String {
    match key {
        ' ' => "<space>".into(),
        '\x1b' => "<esc>".into(),
        '\n' | '\r' => "<enter>".into(),
        key => key.into(),
    }
}
