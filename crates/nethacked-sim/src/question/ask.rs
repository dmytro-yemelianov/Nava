//! The general question (C `yn_function`, `getlin`, a menu) with its continuation:
//! what was asked, how it is answered and what goes on with the answer. A card that
//! asks something new adds its [`Then`] and the arm of [`SimulationWorld::resume`].
//! `paranoid_ynq` and `paranoid_query` stand on it (`word.rs`).

use nethacked_arena::{DLevel, ItemId};
use nethacked_core::{ActionAst, Reply};
use nethacked_types::Coord;
use serde::{Deserialize, Serialize};

use super::debug::DebugAsk;
use super::{PendingQuestion, QuestionKind, QuestionRow, QuestionView, TeleportAfter};
use crate::actions::DropRest;
use crate::cmd_menu::MenuCmd;
use crate::cmdq::{Behind, Canned};
use crate::events::GameEvent;
use crate::help::ExtList;
use crate::menus::{MenuObj, Pick};
use crate::pager::InfoStep;
use crate::shk::PayEach;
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
    /// `yn_function` with "ynq m": [`Said::Line`] is the `m`.
    YesNoQuitMenu,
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
    /// The object of a queued command, with what the queue has behind it.
    CannedObject {
        #[serde(with = "canned")]
        cmd: Canned,
        behind: Option<Behind>,
    },
    /// `O`: the menu of the options, with the names of its rows.
    Options { names: Vec<String> },
    /// `O`: the new value of a compound option.
    OptionValue { name: String },
    /// `D`: the menu of kinds, one row for each of `picks`.
    DropClasses { picks: Vec<Pick> },
    /// `m p`: "Itemized billing?".
    PayItemized { run: PayEach },
    /// `m p`: whether she pays for this thing.
    PayThing { run: PayEach },
    /// The places a level teleport can go to, by the menu's rows.
    LevelPort {
        levels: Vec<DLevel>,
        after: TeleportAfter,
    },
    /// `D`: "Really autoselect All?" of the kinds picked, each with its count.
    DropAuto { picks: Vec<(Pick, u32)> },
    /// `D`: the menu of things, one row for each of `items`.
    DropThings { items: Vec<MenuObj> },
    /// do.c `better_not_try_to_drop_that` of `obj`; `D` goes on with `drops`.
    DropCorpse {
        obj: ItemId,
        drops: Option<DropRest>,
    },
    /// The menu of what can be done with `obj` (I2), or what `action`, picked there, asks.
    ItemActions {
        obj: ItemId,
        action: Option<ActionAst>,
    },
    /// invent.c `doorganize_core`: the slot for `obj`, or for `count` of it, asked for the
    /// `tries`th time.
    AdjustSlot {
        obj: ItemId,
        count: Option<u32>,
        tries: u32,
    },
    /// The menu of the letters in use, one to a row, that `?` shows there.
    UsedLetter {
        obj: ItemId,
        count: Option<u32>,
        tries: u32,
        letters: Vec<char>,
    },
    /// `/`: its menu, with the letter and the group accelerator of each row.
    LookMenu { picks: Vec<(char, Option<char>)> },
    /// `/`: the object of the pack to look up.
    LookItem,
    /// `/`: "Specify what?"
    LookWord,
    /// "More info?" about the first of `steps`; the cursor goes on from `again`.
    MoreInfo {
        steps: Vec<InfoStep>,
        again: Option<Coord>,
    },
    /// `?`: its menu.
    HelpMenu,
    /// `#?`: its menu, or the phrase to search for.
    ExtList { list: ExtList },
    /// `&`: the key.
    WhatDoes,
    /// `#therecmdmenu`: the way to the square.
    ThereWay,
    /// What can be done with the square `at`, with the command of each row.
    SquareMenu { at: Coord, picks: Vec<MenuCmd> },
    /// The new name of the monster at `at`.
    NameMonster { at: Coord },
    /// The menu of a square: the spell to cast.
    SpellToCast,
    /// The reroll of a new hero.
    Reroll,
    /// "Do you want a tutorial?".
    Tutorial,
    /// do_wear.c `better_not_take_that_off`; `rest` is what `A` has still to select.
    GlovesOff {
        gloves: ItemId,
        rest: Option<Vec<ItemId>>,
    },
    /// cmd.c `enter_explore_mode`.
    Explore,
    /// do.c `dodown`: the gate to Gehennom.
    EnterGehennom,
    /// end.c `done`: "Die?" of the explore and debug modes.
    Die,
    /// What only the debug mode asks.
    Debug(DebugAsk),
    /// getpos.c `getpos_menu` of `m _`: the squares that its rows stand for.
    TravelGoal { goals: Vec<Coord> },
    /// What `^A` asks before it runs `action` again.
    Repeated { action: ActionAst },
}

/// The queue is never saved; a question that holds one of its commands is, with what that
/// command still takes from the queue.
mod canned {
    use super::Canned;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    const ALL: [Canned; 12] = [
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
    /// The default of the `yn_function` that asks it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default: Option<char>,
    /// The energy the command spent before it asked.
    pub spent: u32,
}

impl AskQuestion {
    pub(super) fn view(&self) -> QuestionView {
        let (kind, rows, heads) = match &self.form {
            AskForm::YesNo => (QuestionKind::YesNo, Vec::new(), Vec::new()),
            AskForm::YesNoQuit => (QuestionKind::YesNoQuit, Vec::new(), Vec::new()),
            AskForm::YesNoAllQuit => (QuestionKind::YesNoAllQuit, Vec::new(), Vec::new()),
            AskForm::YesNoQuitMenu => (QuestionKind::YesNoQuitMenu, Vec::new(), Vec::new()),
            AskForm::Line => (QuestionKind::Text, Vec::new(), Vec::new()),
            AskForm::Menu { rows, heads } => (QuestionKind::Menu, rows.clone(), heads.clone()),
        };
        QuestionView {
            text: self.prompt.clone(),
            kind,
            rows,
            heads,
            default: self.default,
            browse: None,
            ticked: None,
        }
    }
}

/// The answer a form takes from `reply`; `None`: C keeps asking.
fn said(form: &AskForm, reply: Reply) -> Option<Said> {
    use AskForm as F;
    Some(match (form, reply) {
        (F::YesNo, Reply::Quit) => Said::No,
        (F::YesNo | F::YesNoQuit | F::YesNoAllQuit | F::YesNoQuitMenu, Reply::Yes) => Said::Yes,
        (F::YesNo | F::YesNoQuit | F::YesNoAllQuit | F::YesNoQuitMenu, Reply::No) => Said::No,
        (F::YesNoQuit | F::YesNoAllQuit | F::YesNoQuitMenu, Reply::Quit) => Said::Quit,
        (F::YesNoQuitMenu, Reply::Text(key)) if key == "m" => Said::Line(key),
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
        // C: hack.h y_n, ynq, nyaq
        let default = match form {
            AskForm::YesNo | AskForm::YesNoAllQuit => Some('n'),
            AskForm::YesNoQuit | AskForm::YesNoQuitMenu => Some('q'),
            AskForm::Line | AskForm::Menu { .. } => None,
        };
        self.pending = Some(PendingQuestion::Ask(AskQuestion {
            prompt,
            form,
            then,
            default,
            spent: 0,
        }));
    }

    /// [`Self::ask`] for a `yn_function` that is not C's macro: `default` is its own.
    pub(crate) fn ask_or(&mut self, default: char, prompt: String, form: AskForm, then: Then) {
        self.ask(prompt, form, then);
        if let Some(PendingQuestion::Ask(q)) = &mut self.pending {
            q.default = Some(default);
        }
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
            Then::CannedObject { cmd, behind } => {
                self.canned_object_named(cmd, behind, said, events);
            }
            Then::Options { names } => self.option_picked(&names, said, events),
            Then::OptionValue { name } => self.option_typed(&name, said, events),
            Then::DropThings { items } => self.drop_picked(&items, said, events),
            Then::DropClasses { picks } => self.drop_kinds_picked(&picks, said, events),
            Then::DropAuto { picks } => self.drop_auto_answered(picks, said, events),
            Then::DropCorpse { obj, drops } => {
                self.drop_corpse_answered(obj, drops, said == Said::Yes, events);
            }
            Then::LookMenu { picks } => self.look_picked(&picks, said, events),
            Then::LookItem => self.look_item_picked(said, events),
            Then::LookWord => self.look_word_typed(said, events),
            Then::MoreInfo { steps, again } => {
                self.answer_more_info(steps, again, said == Said::Yes, events);
            }
            Then::HelpMenu => self.help_picked(said, events),
            Then::ExtList { list } => self.ext_list_answered(list, said),
            Then::WhatDoes => self.whatdoes_told(said, events),
            Then::ThereWay => self.there_way_told(said, events),
            Then::SquareMenu { at, picks } => {
                self.square_menu_picked((at, &picks), said, events);
            }
            Then::NameMonster { at } => self.monster_named(at, said, events),
            Then::SpellToCast => self.spell_to_cast_picked(said),
            Then::GlovesOff { gloves, rest } => {
                self.gloves_off_answered(gloves, rest, said == Said::Yes, events);
            }
            Then::Reroll => self.reroll_answered(said, events),
            Then::Tutorial => self.tutorial_answered(said, events),
            Then::Explore => self.explore_mode_answered(said == Said::Yes, events),
            Then::AdjustSlot { obj, count, tries } => {
                self.slot_answered(obj, (count, tries), said, events);
            }
            Then::UsedLetter {
                obj,
                count,
                tries,
                letters,
            } => self.used_letter_picked(obj, (count, tries), &letters, said, events),
            Then::PayItemized { run } => self.itemized_answered(run, said, events),
            Then::PayThing { run } => self.thing_paid_answered(run, said == Said::Yes, events),
            Then::LevelPort { levels, after } => {
                self.level_port_picked(&levels, after, said, events)
            }
            Then::EnterGehennom => self.enter_gehennom_answered(said == Said::Yes, events),
            Then::Die => self.die_answered(said == Said::Yes),
            Then::Debug(ask) => self.debug_answered(ask, said, events),
            Then::ItemActions { obj, action } => {
                self.item_deed_answered(obj, action, said, events);
            }
            // none picked: a pick is `travel_goal_picked`'s
            Then::TravelGoal { .. } => {}
            Then::Repeated { action } => self.repeated_answered(action, said),
        }
    }

    /// The rows of a menu of everything she carries.
    pub(crate) fn pack_rows(&self) -> Vec<QuestionRow> {
        (self.invent().into_iter())
            .map(|item| self.pack_row(item))
            .collect()
    }

    /// One of [`Self::pack_rows`].
    pub(crate) fn pack_row(&self, item: ItemId) -> QuestionRow {
        QuestionRow {
            item,
            letter: self.inv_letter(item),
            text: self.doname(item),
        }
    }
}
