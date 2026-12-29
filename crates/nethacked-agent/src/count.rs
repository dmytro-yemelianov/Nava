//! C's repeat count (cmd.c parse, get_count; allmain.c moveloop_core):
//! digits typed before a command build a count, and the command then runs
//! up to that many times, a step each, in one `Done`.

use nethacked_i18n::Messages;
use nethacked_sim::ecmd::Typed;
use nethacked_sim::ActionAst;
use nethacked_types::LARGEST_INT;

use crate::command::{refuse, Answer, Command, Reply};
use crate::message_types::Said;
use crate::session::AgentSession;

impl AgentSession {
    /// One digit of the count; no time passes. C echoes "Count: N" from the
    /// second digit on (`cnt > 9`) and keeps it out of the message history
    /// (`SUPPRESS_HISTORY`, `GC_NOFLAGS`).
    // C: cmd.c get_count
    pub(crate) fn count_digit(&mut self, digit: u8) -> Reply {
        if digit > 9 {
            return refuse("");
        }
        self.count = (self.count * 10 + u32::from(digit)).min(LARGEST_INT);
        let echo = self.count > 9;
        let text = echo.then(|| Messages::count_prompt(self.count, self.world().locale));
        refuse(text.unwrap_or_default())
    }

    /// The command and what is left of its count (C `parse` sets `multi`; each
    /// step takes one off) until C's loop stops: the count is used up,
    /// `nomul(0)` cut it short (an attack, `stop_occupation`,
    /// `interrupt_multi`), the command took no time or failed, or the game
    /// ended. C's `lookaround` returns at once for a count (`context.run` is
    /// 0), and its `monster_nearby` check is the occupation's, inside the
    /// step. A question ends the `Done`, and the rest runs after its answer.
    // C: allmain.c moveloop_core
    pub(crate) fn act_counted(&mut self, action: ActionAst, count: u32) -> Reply {
        if !matches!(action, ActionAst::Answer(_)) {
            let typed = Typed::Action(action.clone());
            self.world_mut().count_command(typed, count);
        }
        let messages = self.step_through(action);
        Reply::Done {
            events: self.last_events.clone(),
            messages,
            observation: self.get_observation(),
        }
    }

    /// `action`, and then the counted command as often as is left of its count.
    // C: allmain.c moveloop_core
    pub(crate) fn step_through(&mut self, mut action: ActionAst) -> Vec<String> {
        let (mut events, mut said) = (Vec::new(), Said::default());
        loop {
            let lines = self.step_lines(action);
            said.extend(self.with_places(lines));
            // the window of a pile the engine's `check_here` looked at
            said.lines.extend(self.world_mut().here_window());
            events.append(&mut self.last_events);
            match self.world_mut().counted_again() {
                Some(Typed::Action(next)) => action = next,
                Some(Typed::Client(command)) => {
                    self.client_again = Some(command);
                    break;
                }
                None => break,
            }
        }
        self.set_last_events(events);
        let messages = self.keep_places(said);
        self.remember_lines(&messages);
        messages
    }

    /// The frontend's own command that the rest of its count runs once more, given once: the
    /// frontend runs it as if it were typed, but does not count it again.
    // C: allmain.c moveloop_core
    pub fn take_client_again(&mut self) -> Option<String> {
        self.client_again.take()
    }
}

/// Whether a count applies to `cmd`. C's `dopickup`, `dopay`,
/// `doswapweapon`, `dowield`, `doquiver_core` and `ok_to_throw` (`t`, `f`:
/// the count is the shot limit) set `multi = 0`. A command that asked
/// something runs once: C would ask again for each repeat, and one call
/// has one set of answers.
pub(crate) fn repeats(cmd: &Command, answers: &[Answer]) -> bool {
    use Command::*;
    let once = matches!(cmd, Pickup | Pay | Swap | Wield | Quiver | Throw | Fire);
    answers.is_empty() && !once
}
