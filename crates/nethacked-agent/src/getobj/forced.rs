//! `force_invmenu`: an item prompt is a list at once, with the question for
//! its title (C invent.c getobj, display_pickinv).

use nethacked_i18n::Messages;
use nethacked_sim::SimulationWorld;

use super::{carried_ids, Answers, Fit};
use crate::command::{refuse, Answer, ItemChoice, MenuMode, Prompt, PromptKind, Reply};
use crate::menus::{heading, line, MenuAsk, Row};

/// What a row of the list stands for: a letter of the pack, `-`, or the row
/// that turns to the other list (`*`, `?`).
type Picks = Option<(char, u32)>;

/// The next answer to the item prompt `prompt`; `Err` asks for it.
// The error is an Ask or a Refused reply, never the large Done.
#[allow(clippy::result_large_err)]
pub(crate) fn next_answer(
    w: &SimulationWorld,
    prompt: &Prompt,
    hands: Fit,
    answers: &mut Answers,
) -> Result<Answer, Reply> {
    let forced = w.options.screen.force_invmenu;
    let mut whole =
        matches!(&prompt.kind, PromptKind::Item { candidates, .. } if candidates.is_empty());
    loop {
        let said: String = answers.said().iter().map(|l| format!("{l}  ")).collect();
        let text = format!("{said}{}", prompt.text);
        let PromptKind::Item {
            verb,
            candidates,
            all,
        } = &prompt.kind
        else {
            let ask = || {
                Reply::Ask(Prompt {
                    text,
                    ..prompt.clone()
                })
            };
            return answers.take().cloned().ok_or_else(ask);
        };
        if !forced {
            let ask = || {
                Reply::Ask(Prompt {
                    text,
                    ..prompt.clone()
                })
            };
            return answers.take().cloned().ok_or_else(ask);
        }
        let list = List {
            verb,
            candidates,
            all,
            hands,
            whole,
        };
        match list.pick(w, &text, answers)? {
            Picked::Answer(answer) => return Ok(answer),
            Picked::Turn => whole = !whole,
        }
    }
}

struct List<'a> {
    verb: &'a str,
    candidates: &'a [ItemChoice],
    all: &'a [ItemChoice],
    hands: Fit,
    whole: bool,
}

enum Picked {
    Answer(Answer),
    /// The other list was asked for.
    Turn,
}

impl List<'_> {
    #[allow(clippy::result_large_err)]
    fn pick(
        &self,
        w: &SimulationWorld,
        text: &str,
        answers: &mut Answers,
    ) -> Result<Picked, Reply> {
        let mut rows = self.rows(w);
        // C's title is the question without the letters in brackets
        let title = text.rsplit_once(" [").map_or(text, |(title, _)| title);
        let menu = MenuAsk {
            id: "getobj",
            title: title.to_string(),
            how: MenuMode::One,
        };
        let picked = match answers.take() {
            None => return Err(menu.ask(&mut rows)),
            Some(Answer::Cancel) => return Err(refuse(Messages::never_mind(w.locale))),
            Some(answer) => match answer.picks() {
                Some(picks) => picks,
                None => return Ok(Picked::Answer(answer.clone())),
            },
        };
        let row = picked.first().and_then(|&(row, count)| {
            let (letter, _) = rows.get(row)?.0?;
            Some((letter, count))
        });
        Ok(match row {
            // C: an empty pick is a quit character
            None => return Err(refuse(Messages::never_mind(w.locale))),
            Some(('*' | '?', _)) => Picked::Turn,
            Some((letter, 0)) => Picked::Answer(Answer::Item(letter)),
            Some((letter, count)) => Picked::Answer(Answer::ItemCount(letter, count)),
        })
    }

    /// C display_pickinv: the hands, the items under their classes, and the
    /// row that turns to the other list.
    fn rows(&self, w: &SimulationWorld) -> Vec<Row<(char, u32)>> {
        let loc = w.locale;
        let sorted = w.options.sortpack;
        let mut rows = Vec::new();
        let head = |text: &str| -> Row<(char, u32)> { (None, heading(text.to_string())) };
        let pick = |letter: char, text: String| -> (Picks, _) {
            (Some((letter, 0)), line(text, letter.to_string()))
        };
        let shown = if self.whole {
            self.all
        } else {
            self.candidates
        };
        if self.hands != Fit::Exclude && (self.whole || self.hands == Fit::Suggest) {
            if sorted {
                rows.push(head(Messages::miscellaneous_heading(loc)));
            }
            rows.push(pick('-', w.getobj_hands_row(self.verb)));
        }
        let pack = carried_ids(w);
        let mut class = None;
        for choice in shown {
            let id = choice.index.and_then(|i| pack.get(i).copied());
            let of = id.map_or(nethacked_types::ItemClass::Coin, |id| {
                w.arena.items[id].class
            });
            if sorted && class != Some(of) {
                rows.push(head(&Messages::let_to_name(Some(of), false, loc)));
                class = Some(of);
            }
            let (value, mut item) = pick(choice.letter, choice.name.clone());
            item.symbol = w.menu_glyph(id);
            rows.push((value, item));
        }
        // C: `*` unless all is listed, `?` over the whole list
        let turn = match self.whole {
            true => Some(('?', false)),
            false => (self.candidates.len() < self.all.len() || self.hands == Fit::Downplay)
                .then_some(('*', true)),
        };
        if let Some((key, everything)) = turn {
            rows.push(head(Messages::special_heading(loc)));
            rows.push(pick(key, Messages::list_row(everything, loc).to_string()));
        }
        rows
    }
}
