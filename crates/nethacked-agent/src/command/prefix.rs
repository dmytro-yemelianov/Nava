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
            self.stop_after.clear();
            return self.show(Vec::new());
        }
        let line = Messages::double_m_prefix(self.world().locale).to_string();
        // C: a `Norep`, which the same line shown last silences
        let lines = match line == self.prevmsg {
            true => Vec::new(),
            false => self.tell(vec![line], false),
        };
        self.show(lines)
    }

    /// A command named after `#` that does not take the `m` before it: C says that `m`
    /// has no effect, and the command runs. A frontend calls it once, before
    /// [`Self::command`], and shows the line.
    // C: cmd.c doextcmd, accept_menu_prefix
    pub fn typed_by_name(&mut self, cmd: &Command) -> Option<String> {
        let (name, _) = self.unwanted_prefix(cmd)?;
        let line = Messages::m_prefix_no_effect(name, self.world().locale);
        self.tell(vec![line], false).pop()
    }

    /// A key's command that does not take the `m` before it: both are forgotten.
    // C: cmd.c rhack, accept_menu_prefix
    pub(super) fn refuse_prefixed(&mut self, cmd: &Command) -> Option<Reply> {
        let (_, message) = self.unwanted_prefix(cmd)?;
        self.world_mut().forget_command();
        Some(self.remember(refuse(message), &[]))
    }

    /// The name of a command that refuses the pending `m`, and C's refusal of its key;
    /// the prefix and the count are then forgotten.
    fn unwanted_prefix(&mut self, cmd: &Command) -> Option<(&'static str, String)> {
        use Command::{Fight, Move, Run, Rush, RushMove, ShiftMove};
        // the moves take it, and the other prefixes wait for one
        let moves = matches!(
            cmd,
            Move(_) | ShiftMove(_) | RushMove(_) | Run | Rush | Fight
        );
        if !self.menu_prefix || moves {
            return None;
        }
        let name = crate::keymap::name_of(cmd)?;
        let message = self.world().refuses_m(name)?;
        self.menu_prefix = false;
        self.count = 0;
        Some((name, message))
    }
}
