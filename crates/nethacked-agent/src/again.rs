//! `^A` and a count for the commands whose prompts the session asks: the engine keeps them as
//! words, which are the command and whether `m` stood before it.

use nethacked_sim::ecmd::Typed;

use crate::command::{Command, Reply};
use crate::session::AgentSession;

/// The words the engine keeps for `cmd`; `None` for what C's `rhack` has no command for.
// C: part of cmd.c rhack
fn words(cmd: &Command, menu: bool) -> Option<String> {
    use Command::*;
    let own = matches!(
        cmd,
        Answer | Count(_) | Reqmenu | Repeat | Disclose | Save | Quit | Itemmenu(_)
    );
    if own {
        return None;
    }
    serde_json::to_string(&(cmd, menu)).ok()
}

fn parsed(words: &str) -> Option<(Command, bool)> {
    serde_json::from_str(words).ok()
}

impl AgentSession {
    /// The command `^A` runs when the last one is the session's: `None` leaves it to the engine.
    // C: cmd.c do_repeat
    pub(crate) fn repeated_command(&mut self) -> Option<Command> {
        let (cmd, menu) = self.world().repeated_client().and_then(parsed)?;
        self.menu_prefix |= menu;
        Some(cmd)
    }

    /// `cmd` is what `^A` repeats from now on; a step it gives the engine takes its place.
    // C: cmd.c rhack
    pub fn record_command(&mut self, cmd: &Command) {
        if let Some(words) = words(cmd, self.menu_prefix) {
            self.world_mut().record_client(words);
        }
    }

    /// What the engine counts for a command: the step's own action, or the command itself
    /// when it asked for something, to be asked again each time.
    // C: cmd.c parse
    pub(crate) fn counted_as(&self, cmd: &Command, asked: bool, action: Typed) -> Typed {
        match words(cmd, self.menu_prefix).filter(|_| asked) {
            Some(words) => Typed::Client(words),
            None => action,
        }
    }

    /// The command that the rest of its count runs once more, given once: the frontend runs it
    /// as if it were typed. The session does not count it again.
    // C: allmain.c moveloop_core
    pub fn take_client_again(&mut self) -> Option<Command> {
        let (cmd, menu) = self.client_again.take().and_then(|w| parsed(&w))?;
        self.menu_prefix |= menu;
        self.rerun = Some(cmd.clone());
        Some(cmd)
    }

    /// The rerun of a counted command came to nothing: its count is over.
    // C: allmain.c moveloop_core (a command that takes no time is not repeated)
    pub(crate) fn end_rerun(&mut self, reply: &Reply) {
        let idle = matches!(reply, Reply::Refused { .. });
        if idle {
            let done = Typed::Client(String::new());
            self.world_mut().count_command(done, 0);
        }
    }
}
