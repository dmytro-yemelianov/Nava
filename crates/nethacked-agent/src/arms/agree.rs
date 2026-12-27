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
    let query = query(w.locale);
    let ask = |text: &str, kind| {
        Reply::Ask(Prompt {
            id: format!("yn_function:{id}"),
            text: text.into(),
            kind,
        })
    };
    if !be_paranoid {
        let choices = "yn".into();
        return match answers.take() {
            None => Err(ask(query, PromptKind::YesNo { choices })),
            Some(Answer::YesNo('y')) => Ok(()),
            Some(_) => Err(refuse("")),
        };
    }
    let mut word = WholeWord::new(w, query, false);
    loop {
        let line = match answers.take() {
            None => return Err(ask(&word.prompt, PromptKind::Text)),
            Some(Answer::Text(line)) => line.as_str(),
            Some(_) => "\u{1b}",
        };
        match word.typed(line) {
            Some(nethacked_core::Reply::Yes) => return Ok(()),
            Some(_) => return Err(refuse("")),
            None => {}
        }
    }
}
