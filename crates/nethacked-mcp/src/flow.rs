//! What a call has said so far, and the question it leaves open.

use std::collections::VecDeque;

use nethacked_agent::{Answer, Command, GameObservation, MenuMode, Prompt, PromptKind};
use nethacked_sim::GameEvent;
use serde::{Deserialize, Serialize};

use crate::turn::{Used, Window};

/// A question that waits for its answer, with the command and the answers so far.
pub(crate) struct Open {
    pub(crate) cmd: Command,
    pub(crate) answers: Vec<Answer>,
    pub(crate) prompt: Prompt,
    /// The `m` and the count that wait with the command.
    pub(crate) prefix: Prefix,
    /// The lines said before the question, which were told with it.
    pub(crate) said: Vec<String>,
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
    pub(crate) stepped: bool,
    pub(crate) used: Vec<Used>,
    pub(crate) unused: Vec<Option<String>>,
    /// The squares the hero went over.
    pub(crate) squares: usize,
    /// The last answer taken was Escape or no.
    pub(crate) left: bool,
    /// The lines the client has already, told with the question that the call answers.
    pub(crate) heard: Vec<String>,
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
    pub(crate) fn step(
        &mut self,
        events: &[GameEvent],
        messages: Vec<String>,
        seen: &GameObservation,
    ) {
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

    /// The answer `text`, read as `answer`, went to `prompt`.
    pub(crate) fn took(&mut self, prompt: &Prompt, text: Option<&str>, answer: Option<&Answer>) {
        // a window has a prompt of no words
        let question = match prompt.text.is_empty() {
            true => "(a window with no question)".to_string(),
            false => prompt.text.clone(),
        };
        self.used.push(Used {
            question,
            answer: text.map(String::from),
        });
        self.left = matches!(answer, Some(Answer::Cancel | Answer::YesNo('n' | 'q')));
    }

    /// After a square, `.` or `,` confirms it: it is no answer to the next question.
    pub(crate) fn confirmed(&mut self, prompt: &Prompt, given: &mut VecDeque<Option<&str>>) {
        let confirms = matches!(given.front(), Some(Some("." | ",")));
        if confirms && prompt.kind == PromptKind::Position {
            self.used.push(Used {
                question: prompt.text.clone(),
                answer: given.pop_front().flatten().map(String::from),
            });
        }
    }

    /// Drops the first message that is `line`; the windows stay where they were.
    fn drop_line(&mut self, line: &str) {
        let Some(at) = self.messages.iter().position(|said| said == line) else {
            return;
        };
        self.messages.remove(at);
        let after = self.windows.iter_mut().filter(|window| window.after > at);
        after.for_each(|window| window.after -= 1);
    }

    /// Takes out what the client has: the lines told with the question it answered, and the
    /// questions answered, which C also prints; and C's blank lines, which only lay out a window.
    pub(crate) fn once(&mut self) {
        while self.messages.iter().any(String::is_empty) {
            self.drop_line("");
        }
        for line in std::mem::take(&mut self.heard) {
            self.drop_line(&line);
        }
        let asked: Vec<String> = self.used.iter().map(|u| u.question.clone()).collect();
        for question in asked {
            self.drop_line(&question);
        }
    }

    /// Whether `prompt` is a window that nothing answers, taken as shown.
    pub(crate) fn turned(&mut self, prompt: &Prompt) -> bool {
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
