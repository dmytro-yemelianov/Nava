//! `query_menu`: a yes-or-no question shown as a menu (C cmd.c
//! yn_function_menu). The prompt stays `YesNo`; a frontend that shows this
//! menu answers it with the picked row's key, and with the default when
//! nothing is picked.

use nethacked_i18n::Messages;

use crate::command::{MenuItem, Prompt, PromptKind};
use crate::session::AgentSession;

/// C `ynchars`, `ynqchars`, `ynaqchars`, `rightleftchars`, `hidespinchars`.
const MENUABLE: [&str; 5] = ["yn", "ynq", "ynaq", "rl", "hsq"];

impl AgentSession {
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
