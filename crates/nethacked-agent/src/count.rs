//! C's repeat count (cmd.c parse, get_count; allmain.c moveloop_core):
//! digits typed before a command build a count, and the command then runs
//! up to that many times, a step each, in one `Done`.

use nethacked_i18n::Messages;
use nethacked_sim::ecmd::Typed;
use nethacked_sim::ActionAst;
use nethacked_types::LARGEST_INT;

use crate::command::{refuse, Command, Reply};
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

    /// Backspace or Delete (`'\x08'`, `'\x7f'`) while a count is typed takes its last digit
    /// off; `None`: no count to shorten, and the key is the command it is bound to. A count
    /// erased to nothing is still being typed until the next such key.
    // C: cmd.c get_count
    pub fn erase_count(&mut self, key: char) -> Option<Reply> {
        if !matches!(key, '\x08' | '\x7f') || self.count == 0 {
            return None;
        }
        self.count /= 10;
        let loc = self.world().locale;
        Some(refuse(match self.count {
            0 => Messages::count_erased(loc),
            left => Messages::count_prompt(left, loc),
        }))
    }

    /// The command and what is left of its count (C `parse` sets `multi`; each
    /// step takes one off) until C's loop stops: the count is used up,
    /// `nomul(0)` cut it short (an attack, `stop_occupation`,
    /// `interrupt_multi`), the command took no time or failed, or the game
    /// ended. C's `lookaround` returns at once for a count (`context.run` is
    /// 0), and its `monster_nearby` check is the occupation's, inside the
    /// step. A question ends the `Done`, and the rest runs after its answer.
    // C: allmain.c moveloop_core
    pub(crate) fn act_counted(&mut self, action: ActionAst, count: Option<(Typed, u32)>) -> Reply {
        if let Some((typed, count)) = count {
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
}

/// Whether a count applies to `cmd`. C's `dopickup`, `dopay`,
/// `doswapweapon`, `dowield`, `doquiver_core` and `ok_to_throw` (`t`, `f`:
/// the count is the shot limit) set `multi = 0`.
pub(crate) fn repeats(cmd: &Command) -> bool {
    use Command::*;
    // the comfort rules' `explore` sets the count of its own steps
    !matches!(
        cmd,
        Pickup | Pay | Swap | Wield | Quiver | Throw | Fire | Explore
    )
}
