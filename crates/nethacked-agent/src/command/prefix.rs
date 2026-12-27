//! The prefix `m` before a command.

use nethacked_i18n::Messages;

use super::{refuse, Command, Reply};
use crate::session::AgentSession;

impl AgentSession {
    /// `m`: it holds for the next command; after another `m` both are forgotten.
    // C: cmd.c do_reqmenu
    pub(super) fn menu_prefix_typed(&mut self) -> Reply {
        self.menu_prefix = !self.menu_prefix;
        if self.menu_prefix {
            return self.show(Vec::new());
        }
        let line = Messages::double_m_prefix(self.world().locale).to_string();
        self.remember_lines(std::slice::from_ref(&line));
        self.show(vec![line])
    }

    /// A command that does not take the `m` before it: both are forgotten.
    // not modelled: after `#` C says that `m` has no effect and runs the command; a
    // `Command` does not tell a key from a name typed after `#` (M8)
    // C: cmd.c rhack, accept_menu_prefix
    pub(super) fn refuse_prefixed(&mut self, cmd: &Command) -> Option<Reply> {
        use Command::{Fight, Move, Run, Rush, ShiftMove};
        // the moves take it, and the other prefixes wait for one
        if !self.menu_prefix || matches!(cmd, Move(_) | ShiftMove(_) | Run | Rush | Fight) {
            return None;
        }
        let name = crate::keymap::name_of(cmd)?;
        let message = self.world().refuses_m(name)?;
        self.menu_prefix = false;
        self.count = 0;
        Some(self.remember(refuse(message), &[]))
    }
}
