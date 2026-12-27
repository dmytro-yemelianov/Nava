//! The general question (C `yn_function`, `getlin`, a menu) with its continuation:
//! what was asked, how it is answered and what goes on with the answer. A card that
//! asks something new adds its [`Then`] and the arm of [`SimulationWorld::resume`].
//! `paranoid_ynq` and `paranoid_query` stand on it (`word.rs`).

use nethacked_arena::ItemId;
use nethacked_core::Reply;
use serde::{Deserialize, Serialize};

use super::debug::DebugAsk;
use super::{PendingQuestion, QuestionKind, QuestionRow, QuestionView};
use crate::actions::DropRest;
use crate::cmdq::Canned;
use crate::end::{EndHow, Killer};
use crate::events::GameEvent;
use crate::menus::{MenuObj, Pick};
use crate::world::{say, SimulationWorld};

/// How the question is put.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AskForm {
    /// `y_n`: Escape is no.
    YesNo,
    /// `ynq`.
    YesNoQuit,
    /// `nyaq`.
    YesNoAllQuit,
    /// A line of text (`getlin`).
    Line,
    /// A menu of rows.
    Menu {
        rows: Vec<QuestionRow>,
        heads: Vec<(usize, String)>,
    },
}

/// What goes on with the answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Then {
    /// apply.c `do_break_wand`.
    BreakWand { wand: ItemId },
    /// The object of a queued command.
    CannedObject(#[serde(with = "canned")] Canned),
    /// `O`: the menu of the options, with the names of its rows.
    Options { names: Vec<String> },
    /// `O`: the new value of a compound option.
    OptionValue { name: String },
    /// `D`: the menu of kinds, one row for each of `picks`.
    DropClasses { picks: Vec<Pick> },
    /// `D`: "Really autoselect All?" of the kinds picked, each with its count.
    DropAuto { picks: Vec<(Pick, u32)> },
    /// `D`: the menu of things, one row for each of `items`.
    DropThings { items: Vec<MenuObj> },
    /// do.c `better_not_try_to_drop_that` of `obj`; `D` goes on with `drops`.
    DropCorpse {
        obj: ItemId,
        drops: Option<DropRest>,
    },
    /// The menu of what can be done with `obj` (I2).
    ItemActions { obj: ItemId },
    /// "More info?" about the encyclopedia's `name` (L1).
    MoreInfo { name: String },
    /// The reroll of a new hero.
    Reroll,
    /// do_wear.c `better_not_take_that_off`; `rest` is what `A` has still to select.
    GlovesOff {
        gloves: ItemId,
        rest: Option<Vec<ItemId>>,
    },
    /// cmd.c `enter_explore_mode`.
    Explore,
    /// end.c `done`: "Die?" of the explore and debug modes.
    Die { how: EndHow, killer: Killer },
    /// What only the debug mode asks.
    Debug(DebugAsk),
}

/// The queue is never saved; a question that holds one of its commands is.
mod canned {
    use super::Canned;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    const ALL: [Canned; 13] = [
        Canned::Apply,
        Canned::Rub,
        Canned::Drop,
        Canned::Wield,
        Canned::Wear,
        Canned::TakeOff,
        Canned::Eat,
        Canned::Read,
        Canned::Quaff,
        Canned::Invoke,
        Canned::Sacrifice,
        Canned::Throw,
        Canned::Dip,
    ];

    pub(super) fn serialize<S: Serializer>(c: &Canned, s: S) -> Result<S::Ok, S::Error> {
        (*c as u8).serialize(s)
    }

    pub(super) fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Canned, D::Error> {
        let n = usize::from(u8::deserialize(d)?);
        let found = ALL.get(n).copied();
        found.ok_or_else(|| serde::de::Error::custom("no such command"))
    }
}

/// The answer as the continuation reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Said {
    Yes,
    No,
    Quit,
    All,
    Line(String),
    Picks(Vec<(usize, u32)>),
}

impl Said {
    /// What the picks of a menu mean, each row one of `rows`, once each, with their
    /// counts, in the order the window gives them. Nothing if it was closed.
    // C: windows.c select_menu
    pub(crate) fn picked<T: Copy>(self, rows: &[T]) -> Vec<(T, u32)> {
        let Self::Picks(picks) = self else {
            return Vec::new();
        };
        let mut seen = std::collections::BTreeSet::new();
        let new = picks.into_iter().filter(|(row, _)| seen.insert(*row));
        new.filter_map(|(row, count)| Some((*rows.get(row)?, count)))
            .collect()
    }
}

/// The state of [`PendingQuestion::Ask`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AskQuestion {
    pub prompt: String,
    pub form: AskForm,
    pub then: Then,
    /// The energy the command spent before it asked.
    pub spent: u32,
}

impl AskQuestion {
    pub(super) fn view(&self) -> QuestionView {
        let (kind, rows, heads) = match &self.form {
            AskForm::YesNo => (QuestionKind::YesNo, Vec::new(), Vec::new()),
            AskForm::YesNoQuit => (QuestionKind::YesNoQuit, Vec::new(), Vec::new()),
            AskForm::YesNoAllQuit => (QuestionKind::YesNoAllQuit, Vec::new(), Vec::new()),
            AskForm::Line => (QuestionKind::Text, Vec::new(), Vec::new()),
            AskForm::Menu { rows, heads } => (QuestionKind::Menu, rows.clone(), heads.clone()),
        };
        QuestionView {
            text: self.prompt.clone(),
            kind,
            rows,
            heads,
            browse: None,
        }
    }
}

/// The answer a form takes from `reply`; `None`: C keeps asking.
fn said(form: &AskForm, reply: Reply) -> Option<Said> {
    use AskForm as F;
    Some(match (form, reply) {
        (F::YesNo, Reply::Quit) => Said::No,
        (F::YesNo | F::YesNoQuit | F::YesNoAllQuit, Reply::Yes) => Said::Yes,
        (F::YesNo | F::YesNoQuit | F::YesNoAllQuit, Reply::No) => Said::No,
        (F::YesNoQuit | F::YesNoAllQuit, Reply::Quit) => Said::Quit,
        (F::YesNoAllQuit, Reply::All) => Said::All,
        (F::Line, Reply::Text(line)) => Said::Line(line),
        (F::Line, Reply::Quit) => Said::Quit,
        (F::Menu { .. }, Reply::Picks(picks)) => Said::Picks(picks),
        (F::Menu { .. }, Reply::Quit) => Said::Quit,
        _ => return None,
    })
}

impl SimulationWorld {
    /// Asks `prompt` in `form`; `then` goes on with the answer.
    pub(crate) fn ask(&mut self, prompt: String, form: AskForm, then: Then) {
        self.pending = Some(PendingQuestion::Ask(AskQuestion {
            prompt,
            form,
            then,
            spent: 0,
        }));
    }

    /// The answer to [`PendingQuestion::Ask`].
    pub(super) fn answer_ask(&mut self, reply: Reply) -> Vec<GameEvent> {
        let mut events = Vec::new();
        let Some(PendingQuestion::Ask(q)) = self.pending.take() else {
            return events;
        };
        let Some(answer) = said(&q.form, reply) else {
            // C's getlin only shows its prompt again
            say(&mut events, &q.prompt);
            self.pending = Some(PendingQuestion::Ask(q));
            return events;
        };
        self.resume(q.then, answer, &mut events);
        self.scheduler.hero_act(q.spent);
        events
    }

    /// What goes on once the question is answered.
    fn resume(&mut self, then: Then, said: Said, events: &mut Vec<GameEvent>) {
        match then {
            Then::BreakWand { wand } => self.answer_break_wand(wand, said == Said::Yes, events),
            Then::CannedObject(cmd) => match said {
                Said::Picks(picks) => {
                    if let Some(&(row, _)) = picks.first() {
                        self.run_on(cmd, row, events);
                    }
                }
                _ => self.cmdq_clear(crate::cmdq::Cq::Canned),
            },
            Then::Options { names } => self.option_picked(&names, said, events),
            Then::OptionValue { name } => self.option_typed(&name, said, events),
            Then::DropThings { items } => self.drop_picked(&items, said, events),
            Then::DropClasses { picks } => self.drop_kinds_picked(&picks, said, events),
            Then::DropAuto { picks } => self.drop_auto_answered(picks, said, events),
            Then::DropCorpse { obj, drops } => {
                self.drop_corpse_answered(obj, drops, said == Said::Yes, events);
            }
            Then::GlovesOff { gloves, rest } => {
                self.gloves_off_answered(gloves, rest, said == Said::Yes, events);
            }
            Then::Reroll => self.reroll_answered(said, events),
            Then::Explore => self.explore_mode_answered(said == Said::Yes, events),
            Then::Die { how, killer } => self.die_answered(how, killer, said == Said::Yes, events),
            Then::Debug(ask) => self.debug_answered(ask, said, events),
            Then::ItemActions { obj } => self.item_deed_answered(obj, said, events),
            // each card gives its continuation here
            Then::MoreInfo { .. } => {}
        }
    }

    /// The rows of a menu of everything she carries.
    pub(crate) fn pack_rows(&self) -> Vec<QuestionRow> {
        (self.invent().into_iter())
            .map(|item| QuestionRow {
                item,
                letter: self.inv_letter(item),
                text: self.doname(item),
            })
            .collect()
    }
}
