//! The questions that want a whole word (cmd.c `paranoid_ynq`): with a bit of
//! `paranoid_confirmation` she types "yes" where `y` would do.

use nethacked_core::Reply;
use serde::{Deserialize, Serialize};

use super::{AskForm, QuestionKind, QuestionView, Then, QBUFSZ};
use crate::events::GameEvent;
use crate::naming::mungspaces;
use crate::options::PARANOID_CONFIRM;
use crate::world::SimulationWorld;

/// A question put as `paranoid_ynq` puts it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WholeWord {
    /// What is shown.
    pub prompt: String,
    /// The question without its choices.
    query: String,
    /// "quit" is an answer of its own.
    accept_q: bool,
    /// `paranoid_confirm:Confirm`: "no" is typed too.
    confirm: bool,
    tries: u8,
}

/// `paranoid_ynq`'s prompt: the query, cut to C's `QBUFSZ`, and the choices.
// C: cmd.c paranoid_ynq
fn paranoid_prompt(query: &str, prefix: &str, confirm: bool, accept_q: bool) -> String {
    let choices = match (confirm, accept_q) {
        (true, true) => "[yes|no|quit]",
        (true, false) => "[yes|no]",
        (false, true) => "[yes|n|q] (n)",
        (false, false) => "[yes|n] (n)",
    };
    let mut query = query.to_string();
    let k = prefix.len() + 1 + choices.len();
    if query.len() + k > QBUFSZ - 1 {
        let mut end = (QBUFSZ - 1) - k - 4;
        while !query.is_char_boundary(end) {
            end -= 1;
        }
        query.truncate(end);
        query.push_str("...?");
    }
    format!("{prefix}{query} {choices}")
}

impl WholeWord {
    /// `query`, asked by the options of `world`.
    pub fn new(world: &SimulationWorld, query: &str, accept_q: bool) -> Self {
        let confirm = world.paranoid(PARANOID_CONFIRM);
        Self {
            prompt: paranoid_prompt(query, "", confirm, accept_q),
            query: query.to_string(),
            accept_q,
            confirm,
            tries: 6,
        }
    }

    /// The line typed at the prompt; `None` when C asks again, which it does under
    /// `paranoid_confirm:Confirm` for what is neither yes nor no.
    // C: cmd.c paranoid_ynq
    pub fn typed(&mut self, line: &str) -> Option<Reply> {
        let typed = mungspaces(line);
        let is = |word: &str| typed.eq_ignore_ascii_case(word);
        if is("yes") {
            return Some(Reply::Yes);
        }
        if is("quit") || typed.starts_with('\u{1b}') {
            return Some(match self.accept_q {
                true => Reply::Quit,
                false => Reply::No,
            });
        }
        self.tries = self.tries.saturating_sub(1);
        if !self.confirm || is("no") || self.tries == 0 {
            return Some(Reply::No);
        }
        self.prompt = paranoid_prompt(&self.query, "\"Yes\" or \"No\": ", true, self.accept_q);
        None
    }
}

impl SimulationWorld {
    /// Whether `paranoid_confirmation` has `bit` (C `ParanoidQuit` and the like).
    // C: flag.h
    pub fn paranoid(&self, bit: u32) -> bool {
        self.options.paranoid_confirmation & bit != 0
    }

    /// C `paranoid_ynq`: with `be_paranoid` she types the whole word; the answer
    /// comes to `then` as yes, no, or quit where `accept_q`.
    // C: cmd.c paranoid_ynq
    pub(crate) fn paranoid_ynq(
        &mut self,
        be_paranoid: bool,
        prompt: &str,
        accept_q: bool,
        then: Then,
    ) {
        let form = match accept_q {
            true => AskForm::YesNoQuit,
            false => AskForm::YesNo,
        };
        self.ask_or('n', prompt.to_string(), form, then);
        self.in_whole_words(be_paranoid, accept_q);
    }

    /// C `paranoid_query`: yes, or no.
    // C: cmd.c paranoid_query
    pub(crate) fn paranoid_query(&mut self, be_paranoid: bool, prompt: &str, then: Then) {
        self.paranoid_ynq(be_paranoid, prompt, false, then);
    }

    /// The yes or no question that is pending is `paranoid_ynq`'s.
    // C: cmd.c paranoid_ynq
    pub(crate) fn in_whole_words(&mut self, be_paranoid: bool, accept_q: bool) {
        let view = self.pending_question().filter(|_| be_paranoid);
        self.move_ctx.word = view.map(|q| WholeWord::new(self, &q.text, accept_q));
    }

    /// The pending question as its whole word asks it.
    pub(super) fn view_in_words(&self, view: QuestionView) -> QuestionView {
        match &self.move_ctx.word {
            Some(word) => QuestionView {
                text: word.prompt.clone(),
                kind: QuestionKind::Text,
                default: None,
                ..view
            },
            None => view,
        }
    }

    /// The word typed becomes the yes or no of the question under it; `Err`: C asks again.
    // C: cmd.c paranoid_ynq
    pub(super) fn word_as_reply(&mut self, reply: Reply) -> Result<Reply, Vec<GameEvent>> {
        let Some(mut word) = self.move_ctx.word.take() else {
            return Ok(reply);
        };
        let line = match reply {
            Reply::Text(line) => Some(line),
            Reply::Quit => Some("\u{1b}".to_string()),
            _ => None,
        };
        // C's getlin only shows its prompt again
        line.and_then(|line| word.typed(&line)).ok_or_else(|| {
            self.move_ctx.word = Some(word);
            Vec::new()
        })
    }
}
