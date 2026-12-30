//! One call run to its end or to a question: windows turned, the engine's question, the rest
//! of a count and the end of the game follow without a call.

use std::collections::VecDeque;

use nethacked_agent::{
    Answer, Command, EndSummary, GameObservation, MenuMode, Prompt, PromptKind, Reply,
};
use nethacked_sim::GameEvent;
use serde::{Deserialize, Serialize};

use crate::reading::{read, Read};
use crate::seat::Seat;
use crate::turn::{End, Outcome, Window};

/// A question that waits for its answer, with the command and the answers so far.
pub(crate) struct Open {
    pub(crate) cmd: Command,
    pub(crate) answers: Vec<Answer>,
    pub(crate) prompt: Prompt,
    /// The `m` and the count that wait with the command.
    pub(crate) prefix: Prefix,
}

/// What stands before a command.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub(crate) struct Prefix {
    pub(crate) menu: bool,
    pub(crate) count: Option<u32>,
}

/// What a call has said so far.
#[derive(Default)]
pub(crate) struct Told {
    pub(crate) messages: Vec<String>,
    pub(crate) windows: Vec<Window>,
    /// A part of the call was done.
    stepped: bool,
}

impl Told {
    pub(crate) fn say(line: impl Into<String>) -> Self {
        Self {
            messages: vec![line.into()],
            ..Self::default()
        }
    }

    pub(crate) fn window(&mut self, title: &str, lines: Vec<String>) {
        self.windows.push(Window {
            after: self.messages.len(),
            title: title.to_string(),
            lines,
        });
    }

    /// The lines of a step and the windows among them.
    fn step(&mut self, events: &[GameEvent], messages: Vec<String>, seen: &GameObservation) {
        let titles = events.iter().filter_map(|event| match event {
            GameEvent::Page { title, .. } => Some(title.as_str()),
            GameEvent::ShowFile { .. } => Some(""),
            _ => None,
        });
        let before = self.messages.len();
        for ((title, page), &after) in titles.zip(&seen.pages).zip(&seen.page_after) {
            let head = usize::from(!title.is_empty());
            self.windows.push(Window {
                after: before + after,
                title: title.to_string(),
                lines: page[head..].to_vec(),
            });
        }
        self.messages.extend(messages);
        self.stepped = true;
    }

    /// Whether `prompt` is a window that nothing answers, taken as shown.
    fn turned(&mut self, prompt: &Prompt) -> bool {
        match &prompt.kind {
            PromptKind::Page { lines } => self.window(&prompt.text, lines.clone()),
            PromptKind::Menu {
                items,
                mode: MenuMode::None,
            } => self.window(&prompt.text, items.iter().map(|i| i.text.clone()).collect()),
            _ => return false,
        }
        true
    }
}

impl Seat {
    /// The next answer that fits `prompt`, of those given ahead. One that does not fit drops
    /// them all: the question is asked.
    fn ahead(
        &self,
        prompt: &Prompt,
        given: &mut VecDeque<Option<&str>>,
        told: &mut Told,
    ) -> Option<Answer> {
        while let Some(text) = given.pop_front() {
            match read(prompt, text) {
                Read::Answer(answer) => return Some(answer),
                Read::Help => told.window("", self.session.direction_help()),
                Read::Unfit(_) => given.clear(),
            }
        }
        None
    }

    /// The command that follows a step without a call: the engine's question, the end of the
    /// game, the rest of a count.
    fn follows(&mut self) -> Option<Command> {
        if self.session.pending_question().is_some() {
            return Some(Command::Answer);
        }
        if self.over() {
            if let Some(before) = self.before_end.as_mut() {
                before(&mut self.session);
            }
            return Some(Command::Disclose);
        }
        self.session.take_client_again()
    }

    /// The prompt of the question the engine waits on.
    pub(crate) fn engine_question(&mut self) -> Option<Open> {
        self.session.pending_question()?;
        match self.session.command(Command::Answer, &[]) {
            Reply::Ask(prompt) => Some(Open {
                cmd: Command::Answer,
                answers: Vec::new(),
                prompt,
                prefix: Prefix::default(),
            }),
            _ => None,
        }
    }

    /// Runs `cmd` with `answers`, and takes the answers `given` ahead as questions come.
    pub(crate) fn run(
        &mut self,
        mut cmd: Command,
        mut answers: Vec<Answer>,
        mut given: VecDeque<Option<&str>>,
        mut prefix: Prefix,
        told: &mut Told,
    ) -> Outcome {
        self.open = None;
        loop {
            match self.session.command(cmd.clone(), &answers) {
                Reply::Ask(prompt) if told.turned(&prompt) => answers.push(Answer::Cancel),
                Reply::Ask(prompt) => match self.ahead(&prompt, &mut given, told) {
                    Some(answer) => answers.push(answer),
                    None => {
                        self.open = Some(Open {
                            cmd,
                            answers,
                            prompt,
                            prefix,
                        });
                        return Outcome::Ask;
                    }
                },
                Reply::Done {
                    events,
                    messages,
                    observation,
                } => {
                    told.step(&events, messages, &observation);
                    let Some(next) = self.follows() else {
                        return Outcome::Done;
                    };
                    // the same command after the armor's delay still has its `m` and its count;
                    // one run for the rest of a count has not
                    if next != cmd || self.session.waiting_again(&next).is_some() {
                        prefix = Prefix::default();
                    }
                    (cmd, answers) = (next, Vec::new());
                }
                Reply::Refused { message } => return self.refused(message, told),
                Reply::Saved { bytes } => {
                    told.messages.extend(self.session.save_lines());
                    self.saved = Some(bytes);
                    return Outcome::Saved;
                }
                Reply::Ended(summary) => {
                    self.ended(summary);
                    return Outcome::Ended;
                }
            }
        }
    }

    fn refused(&mut self, message: String, told: &mut Told) -> Outcome {
        told.messages
            .extend((!message.is_empty()).then_some(message));
        self.open = self.engine_question();
        match told.stepped {
            true if self.open.is_some() => Outcome::Ask,
            true => Outcome::Done,
            false => Outcome::Refused,
        }
    }

    fn ended(&mut self, summary: EndSummary) {
        // C prints lines of its own only when an answer stopped the disclosure
        let stopped = !summary.lines.is_empty();
        self.end = Some(End {
            how: summary.how.clone(),
            points: summary.score,
            lines: self.session.end_lines(stopped),
        });
        self.summary = Some(summary);
    }
}
