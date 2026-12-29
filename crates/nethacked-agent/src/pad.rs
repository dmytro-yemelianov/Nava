//! The keys as typed under the option `number_pad`, given to a frontend as the keys of the
//! default map (C `cmd.c parse`: the count after `n`).

use nethacked_sim::options::pad_key;

use crate::session::AgentSession;

/// What a typed key is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PadKey {
    /// The key of the default map that does the same.
    Key(char),
    /// The count prefix: nothing to do yet.
    Taken,
    /// Bound to nothing.
    Unbound,
}

impl AgentSession {
    /// `key` as typed: `command` at the top level, where a count is read; else at a
    /// question that asks a way or a square.
    // C: cmd.c parse, getdir
    pub fn pad_key(&mut self, key: char, command: bool) -> PadKey {
        let pad = self.world().options.screen.number_pad;
        if pad > 0 && command {
            // C: cmd.c get_count, the digits after `n`, Backspace and Delete with them
            let counts = key.is_ascii_digit() || matches!(key, '\x08' | '\x7f');
            let erases = matches!(key, '\x08' | '\x7f');
            if erases && self.count == 0 {
                self.counting = false; // get_count gives the key back as a command
            }
            if self.counting && counts {
                return PadKey::Key(key);
            }
            self.counting = key == 'n';
            if self.counting {
                return PadKey::Taken;
            }
        }
        pad_key(pad, key).map_or(PadKey::Unbound, PadKey::Key)
    }

    /// Ends the count that `n` began: C's lives inside one `parse` call, so
    /// whatever runs a command or a line without a typed key drops it.
    // C: cmd.c parse, get_count
    pub fn end_count_mode(&mut self) {
        self.counting = false;
    }
}
