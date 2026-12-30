//! The open question as the host keeps it beside the save, so that it lives through a stop.

use nethacked_agent::{Answer, Command, Reply};
use serde::{Deserialize, Serialize};

use crate::flow::{Open, Prefix};
use crate::seat::Seat;

/// A command that waits for an answer, with the answers it has.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Held {
    cmd: Command,
    answers: Vec<Answer>,
    prefix: Prefix,
    /// The command is run for the rest of a count, which goes on after its answer; with
    /// that, whether the `m` waits.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    again: Option<bool>,
}

impl Seat {
    /// The open question, to be kept.
    pub fn held(&self) -> Option<Held> {
        self.open.as_ref().map(|open| Held {
            cmd: open.cmd.clone(),
            answers: open.answers.clone(),
            prefix: open.prefix,
            again: self.session.waiting_again(&open.cmd),
        })
    }

    /// Asks the question `held` again, of the game it was kept with. Nothing is answered:
    /// the command is given the answers it had, and asks for the next.
    pub fn resume(&mut self, held: Held) {
        let Held {
            cmd,
            answers,
            prefix,
            again,
        } = held;
        self.type_prefix(prefix);
        if let Some(menu) = again {
            self.session.wait_again(&cmd, menu);
        }
        if let Reply::Ask(prompt) = self.session.command(cmd.clone(), &answers) {
            self.open = Some(Open {
                cmd,
                answers,
                prompt,
                prefix,
            });
        }
    }
}
