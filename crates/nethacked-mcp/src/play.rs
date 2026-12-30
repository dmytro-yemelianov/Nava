//! One call run to its end or to a question: windows turned, the engine's question, the rest
//! of a count and the end of the game follow without a call.

use std::collections::VecDeque;

use nethacked_agent::{AgentSession, Answer, Command, EndSummary, Prompt, PromptKind, Reply};
use nethacked_sim::GameEvent;

use crate::flow::{Open, Prefix, Told};
use crate::reading::{read, single, Read, SQUARE};
use crate::seat::Seat;
use crate::turn::{End, Outcome};

/// Takes the lines said before `prompt` out of its text, which begins with them.
fn only_question(session: &AgentSession, prompt: &mut Prompt) -> Vec<String> {
    let mut said = Vec::new();
    for line in session.asked_said() {
        let lead = format!("{line}  ");
        if prompt.text.contains(&lead) {
            prompt.text = prompt.text.replacen(&lead, "", 1);
            said.push(line.clone());
        }
    }
    said
}

/// The squares the hero went over in `events`.
fn squares(session: &AgentSession, events: &[GameEvent]) -> usize {
    let hero = session.view().hero_id();
    let moves = events.iter().filter(|event| {
        matches!(event, GameEvent::ActorMoved { actor, from, to } if *actor == hero && from != to)
    });
    moves.count()
}

impl Seat {
    /// `text` read for `prompt`: a square may also be given by a key of C's cursor.
    pub(crate) fn read_for(&mut self, prompt: &Prompt, text: Option<&str>) -> Read {
        let key = text.and_then(single);
        match key.filter(|_| prompt.kind == PromptKind::Position) {
            Some(key) => match self.session.cursor_jump(&prompt.id, &prompt.text, key) {
                Some(Some(at)) => Read::Answer(Answer::Position(at)),
                Some(None) => Read::Absent(key),
                None => Read::Unfit(SQUARE),
            },
            None => read(prompt, text),
        }
    }

    /// The next answer that fits `prompt`, of those given ahead. One that does not fit leaves
    /// them all unused: the question is asked.
    fn ahead(
        &mut self,
        prompt: &Prompt,
        given: &mut VecDeque<Option<&str>>,
        told: &mut Told,
    ) -> Option<Answer> {
        while let Some(text) = given.pop_front() {
            match self.read_for(prompt, text) {
                Read::Answer(answer) => {
                    told.took(prompt, text, Some(&answer));
                    told.confirmed(prompt, given);
                    return Some(answer);
                }
                Read::Help => {
                    told.took(prompt, text, None);
                    told.window("", self.session.direction_help());
                }
                unfit @ (Read::Unfit(_) | Read::Absent(_)) => {
                    told.messages.push(complaint(text, &unfit));
                    told.unused.push(text.map(String::from));
                    told.unused
                        .extend(given.drain(..).map(|t| t.map(String::from)));
                }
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
            Reply::Ask(mut prompt) => Some(Open {
                said: only_question(&self.session, &mut prompt),
                cmd: Command::Answer,
                answers: Vec::new(),
                prompt,
                prefix: Prefix::default(),
            }),
            _ => None,
        }
    }

    /// Asks `cmd`, which has `answers`, again: it becomes the open question.
    pub(crate) fn ask_anew(&mut self, cmd: Command, answers: Vec<Answer>, prefix: Prefix) {
        if let Reply::Ask(mut prompt) = self.session.command(cmd.clone(), &answers) {
            self.open = Some(Open {
                said: only_question(&self.session, &mut prompt),
                cmd,
                answers,
                prompt,
                prefix,
            });
        }
    }

    /// What a step of `cmd` did, besides what it said.
    fn stepped(
        &mut self,
        cmd: &Command,
        answers: &[Answer],
        events: &[GameEvent],
        told: &mut Told,
    ) {
        self.keep_destination(cmd, answers);
        told.squares += squares(&self.session, events);
    }

    /// The game is saved and closed with `bytes`.
    fn closed(&mut self, bytes: Vec<u8>, told: &mut Told) -> Outcome {
        told.messages.extend(self.session.save_lines());
        self.saved = Some(bytes);
        Outcome::Saved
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
        let mut said = Vec::new();
        let outcome = loop {
            match self.session.command(cmd.clone(), &answers) {
                Reply::Ask(prompt) if told.turned(&prompt) => answers.push(Answer::Cancel),
                Reply::Ask(mut prompt) => {
                    said = only_question(&self.session, &mut prompt);
                    match self.ahead(&prompt, &mut given, told) {
                        Some(answer) => answers.push(answer),
                        None => {
                            self.open = Some(Open {
                                cmd,
                                answers,
                                prompt,
                                prefix,
                                said: said.clone(),
                            });
                            break Outcome::Ask;
                        }
                    }
                }
                Reply::Done {
                    events,
                    messages,
                    observation,
                } => {
                    said.clear();
                    self.stepped(&cmd, &answers, &events, told);
                    told.step(&events, messages, &observation);
                    let Some(next) = self.follows() else {
                        break Outcome::Done;
                    };
                    // the same command after the armor's delay still has its `m` and its count;
                    // one run for the rest of a count has not
                    if next != cmd || self.session.waiting_again(&next).is_some() {
                        prefix = Prefix::default();
                    }
                    (cmd, answers) = (next, Vec::new());
                }
                Reply::Refused { message } => break self.refused(message, told),
                Reply::Saved { bytes } => break self.closed(bytes, told),
                Reply::Ended(summary) => {
                    self.ended(summary);
                    break Outcome::Ended;
                }
            }
        };
        self.settle(outcome, said, told);
        told.unused
            .extend(given.into_iter().map(|t| t.map(String::from)));
        outcome
    }

    /// The lines of the call, each once, then those of the question it leaves open.
    fn settle(&mut self, outcome: Outcome, said: Vec<String>, told: &mut Told) {
        let mut before = told.heard.clone();
        told.once();
        if outcome != Outcome::Ask {
            return;
        }
        let Some(open) = &mut self.open else {
            return;
        };
        let lines = match said.is_empty() {
            true => open.said.clone(),
            false => said,
        };
        for line in &lines {
            match before.iter().position(|had| had == line) {
                Some(at) => drop(before.remove(at)),
                None => told.messages.push(line.clone()),
            }
        }
        open.said = lines;
    }

    /// Where a journey was asked to go, for the reply and for `retravel`.
    fn keep_destination(&mut self, cmd: &Command, answers: &[Answer]) {
        // the engine asks for the square itself after `^A`
        if !matches!(cmd, Command::Travel | Command::Answer) {
            return;
        }
        let square = answers.iter().rev().find_map(|answer| match answer {
            Answer::Position(at) | Answer::Pick(at, _) => Some(*at),
            _ => None,
        });
        self.destination = square.or(self.destination);
    }

    /// A refusal after an answer that left the question, or said no, is the player's own: the
    /// call is done.
    fn refused(&mut self, message: String, told: &mut Told) -> Outcome {
        told.messages
            .extend((!message.is_empty()).then_some(message));
        self.open = self.engine_question();
        match told.stepped || told.left {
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

/// What is said of an answer `text` that was read as `read`, which is none.
pub(crate) fn complaint(text: Option<&str>, read: &Read) -> String {
    let text = text.unwrap_or_default();
    match read {
        Read::Absent(key) => format!("The map shows no `{key}` yet."),
        Read::Unfit(how) => format!("`{text}` does not answer the question. {how}"),
        Read::Answer(_) | Read::Help => String::new(),
    }
}
