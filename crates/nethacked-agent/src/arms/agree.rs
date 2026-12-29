//! The questions before a command that want a yes, or under `paranoid_confirmation` the
//! whole word.

use nethacked_i18n::Locale;
use nethacked_sim::question::WholeWord;
use nethacked_sim::SimulationWorld;

use crate::command::{refuse, Answer, Prompt, PromptKind, Reply};
use crate::getobj::Answers;

/// C `paranoid_query(be_paranoid, query)`: anything but yes refuses the command, which
/// says nothing.
// C: cmd.c paranoid_query
#[allow(clippy::result_large_err)]
pub(crate) fn agreed(
    w: &SimulationWorld,
    id: &str,
    query: fn(Locale) -> &'static str,
    be_paranoid: bool,
    answers: &mut Answers,
) -> Result<(), Reply> {
    match paranoid_ynq(w, id, query(w.locale), (be_paranoid, false), answers)? {
        nethacked_core::Reply::Yes => Ok(()),
        _ => Err(refuse("")),
    }
}

/// C `paranoid_ynq(be_paranoid, query, accept_q)`: yes, no, or quit where `accept_q`.
// C: cmd.c paranoid_ynq
#[allow(clippy::result_large_err)]
pub(crate) fn paranoid_ynq(
    w: &SimulationWorld,
    id: &str,
    query: &str,
    (be_paranoid, accept_q): (bool, bool),
    answers: &mut Answers,
) -> Result<nethacked_core::Reply, Reply> {
    use nethacked_core::Reply as Said;
    let ask = |text: &str, kind| {
        Reply::Ask(Prompt {
            id: format!("yn_function:{id}"),
            text: text.into(),
            kind,
        })
    };
    if !be_paranoid {
        let choices = if accept_q { "ynq" } else { "yn" };
        return match answers.take() {
            None => Err(ask(query, PromptKind::yes_no(choices, Some('n')))),
            Some(Answer::YesNo('y')) => Ok(Said::Yes),
            Some(Answer::YesNo('n')) => Ok(Said::No),
            Some(_) => Ok(Said::Quit),
        };
    }
    let mut word = WholeWord::new(w, query, accept_q);
    loop {
        let line = match answers.take() {
            None => return Err(ask(&word.prompt, PromptKind::Text)),
            Some(Answer::Text(line)) => line.as_str(),
            Some(_) => "\u{1b}",
        };
        if let Some(said) = word.typed(line) {
            return Ok(said);
        }
    }
}
