//! The command API: one call per player command, its prompts answered in order.
//!
//! [`AgentSession::command`] runs a command with the answers given so far. It
//! asks for the next answer it needs ([`Reply::Ask`], the world unchanged),
//! refuses ([`Reply::Refused`], no game time) or steps the world once
//! ([`Reply::Done`]). It builds the [`ActionAst`] that `parse_action` builds
//! for the same choice and adds no mechanics.

use std::borrow::Cow;

use nethacked_data::WandDir;
use nethacked_i18n::Messages;
use nethacked_sim::ecmd::Typed;
use nethacked_sim::options::MessageShow;
use nethacked_sim::{invletter_value, ActionAst, GameEvent, SimulationWorld};
use nethacked_types::{Direction, ItemClass, Locale};

use crate::commands::ZAP_ENERGY;
use crate::count::repeats;
use crate::getobj::{ask_item, carried, carried_ids, Answers, Fit, ItemPick, ItemQuery};
use crate::messages::Paged;
use crate::session::{observe_world, AgentSession};

mod delay;
mod frontend;
mod kinds;
mod prefix;
mod prompt;
pub use kinds::Command;
pub use prompt::{Answer, EndSummary, ItemChoice, MenuItem, MenuMode, Prompt, PromptKind, Reply};

/// The inventory letter of a carried index: `a`-`z`, `A`-`Z`, then `#`
/// (C `NOINVSYM`).
pub fn inventory_letter(index: usize) -> char {
    match index {
        0..=25 => (b'a' + index as u8) as char,
        26..=51 => (b'A' + (index - 26) as u8) as char,
        _ => '#',
    }
}

pub(crate) fn refuse(message: impl Into<String>) -> Reply {
    Reply::Refused {
        message: message.into(),
    }
}

/// What a command comes to once its prompts are answered.
pub(crate) enum Plan {
    /// Step the world once.
    Act(ActionAst),
    /// Step the world once per action, in turn, in one `Done` (C's canned
    /// command queue, queue.rs); `shotlimit` is `f`'s count prefix.
    Queue {
        steps: Vec<ActionAst>,
        shotlimit: Option<u32>,
    },
    /// Pass no time; show these lines.
    Show(Vec<String>),
    /// Pass no time; show these lines and keep them in the ring.
    Tell(Vec<String>),
    /// [`Plan::Tell`] with the events of a cockatrice corpse the look felt
    /// (C `look_here`'s `feel_cockatrice`), whose lines are in the look's.
    Felt(Vec<String>, Vec<GameEvent>),
    /// Save the game and end the session.
    Save,
    /// `#quit`, answered.
    Quit(nethacked_sim::Quitting),
}

/// How a command is counted and remembered.
#[derive(Clone, Copy)]
struct Counting {
    count: u32,
    /// Run again for the rest of its count.
    rerun: bool,
    /// Run by `^A`.
    repeated: bool,
}

impl AgentSession {
    /// Run `cmd` with `answers` to its prompts, in the order they are asked.
    /// A count typed before it ([`Command::Count`]) waits while it asks. A menu
    /// or a list comes dressed as the options of `O` have it.
    pub fn command(&mut self, cmd: Command, answers: &[Answer]) -> Reply {
        self.urgent_said.clear();
        self.after_delay = None;
        self.asked_said.clear();
        let typed = cmd.clone();
        // the answer to the prompt shown last, which `^P` keeps with it
        let shown = self.shown_prompt.take();
        // `^A` of a command of the session's runs that command, which stays recorded
        let again = (cmd == Command::Repeat).then(|| self.repeated_command());
        let again = again.flatten();
        let repeated = again.is_some();
        let (cmd, answers) = match again {
            Some((cmd, mut kept)) => {
                kept.extend_from_slice(answers);
                (cmd, Cow::Owned(kept))
            }
            None => (cmd, Cow::Borrowed(answers)),
        };
        let answered = shown.zip(answers.last());
        if let Some(line) = answered.and_then(|(p, a)| self.answered_line(&p, a)) {
            self.remember_lines(&[line]);
        }
        if !matches!(cmd, Command::Count(_)) {
            self.end_count_mode();
        }
        let mut reply =
            self.when_a_key_is_read(typed, cmd, |s, cmd| s.asked(cmd, &answers, repeated));
        crate::dress::dress(self.world(), &mut reply);
        if let Reply::Ask(prompt) = &reply {
            self.shown_prompt = Some(prompt.clone());
        }
        reply
    }

    fn asked(&mut self, cmd: Command, answers: &[Answer], repeated: bool) -> Reply {
        if let Command::Count(digit) = cmd {
            return self.count_digit(digit);
        }
        if cmd == Command::Reqmenu && self.pending_question().is_none() {
            return self.menu_prefix_typed();
        }
        self.follow_clock();
        if let Some(refused) = self.refuse_prefixed(&cmd) {
            return refused;
        }
        // C is blocked inside the question: only its answer is read.
        if cmd != Command::Answer {
            if let Some(q) = self.pending_question() {
                return refuse(q.text);
            }
        }
        match cmd {
            Command::Options => return self.open_options(),
            Command::OptionsFull => {
                self.menu_prefix = true;
                return self.open_options();
            }
            Command::ExtendedList => return self.extended_list(),
            // the window scrolls; the arm below says why when there is none
            Command::Perminv => self.standing_page += 1,
            _ => {}
        }
        let count = std::mem::take(&mut self.count);
        let repeat = if repeats(&cmd) { count } else { 0 };
        self.prefix = count;
        let rerun = self.rerun.as_ref() == Some(&cmd);
        if !repeated && cmd != Command::Answer {
            self.record_command(&cmd, answers);
        }
        let how = Counting {
            count: repeat,
            rerun,
            repeated,
        };
        let mut reply = self.run(cmd, answers, how);
        self.drop_asked_line(&mut reply);
        self.with_cursor_lines(&mut reply);
        self.sync_drawn();
        self.prefix = 0;
        if rerun {
            self.end_rerun(&reply);
        }
        if !matches!(reply, Reply::Ask(_)) {
            self.rerun = None;
        }
        if matches!(reply, Reply::Ask(_)) {
            self.count = count;
        }
        reply
    }

    /// [`Plan::Felt`].
    fn felt(&mut self, messages: Vec<String>, events: Vec<GameEvent>) -> Reply {
        self.set_last_events(events);
        // C: invent.c dolook, hide_unhide_msgtypes
        let messages = self.tell(messages, true);
        Reply::Done {
            events: self.last_events.clone(),
            messages,
            observation: self.get_observation(),
        }
    }

    /// The count to give the engine with `action`; `None` leaves the count there is.
    fn count_of(
        &self,
        cmd: &Command,
        asked: bool,
        action: &ActionAst,
        how: Counting,
    ) -> Option<(Typed, u32)> {
        if how.rerun || matches!(action, ActionAst::Answer(_)) {
            return None;
        }
        let typed = self.counted_as(cmd, asked, Typed::Action(action.clone()));
        Some((typed, how.count))
    }

    /// [`Self::command`] once its count is known (0: none).
    fn run(&mut self, cmd: Command, answers: &[Answer], how: Counting) -> Reply {
        let mut cursor = Answers::new(answers);
        let plan = self.plan(cmd.clone(), &mut cursor);
        if !cursor.is_spent() {
            return refuse("");
        }
        let stray = cursor.stray.take().map(|key| self.stray_direction(&key));
        // the prefix holds for the command it was typed before, not while it asks
        let requested = match plan {
            Err(Reply::Ask(_)) => false,
            _ => std::mem::take(&mut self.menu_prefix),
        };
        // a queued step's lines were printed before the direction was asked
        let queued = matches!(plan, Ok(Plan::Queue { .. }));
        let before = stray.as_ref().filter(|_| !queued);
        let before = before.map(|said| self.hear(said));
        // the engine tells of its own commands
        let engines = matches!(plan, Ok(Plan::Act(_)));
        // C restores the queue of a command that `^A` ran
        let failed = cursor.failed && !engines && !how.repeated;
        let reply = match plan {
            Ok(Plan::Act(action)) => {
                let action = match requested {
                    true => ActionAst::Request(Box::new(action)),
                    false => action,
                };
                let counted = self.count_of(&cmd, !answers.is_empty(), &action, how);
                self.act_counted(action, counted)
            }
            Ok(Plan::Queue { steps, shotlimit }) => {
                self.act_repeatable(steps, shotlimit, how.repeated)
            }
            Ok(Plan::Tell(messages)) => {
                let messages = self.tell(messages, false);
                self.show(messages)
            }
            Ok(Plan::Felt(messages, events)) => self.felt(messages, events),
            Ok(Plan::Show(messages)) => {
                self.stop_after.clear();
                self.show(messages)
            }
            Ok(Plan::Save) => {
                let said = self.world_mut().before_dosave();
                self.hear(&said);
                Reply::Saved {
                    bytes: self.save_bytes(),
                }
            }
            Ok(Plan::Quit(said)) => self.quit(said),
            Err(reply) => self.unplanned(reply, &cursor),
        };
        if failed {
            self.world_mut().forget_command();
        }
        match stray {
            Some(events) => self.with_stray(events, before, reply),
            None => reply,
        }
    }

    /// The reply of a command that asks or is refused before any step.
    fn unplanned(&mut self, reply: Reply, cursor: &Answers) -> Reply {
        if matches!(reply, Reply::Ask(_)) {
            self.asked_said = [&cursor.ahead[..], cursor.said()].concat();
        }
        self.remember(reply, cursor.said())
    }

    /// C `remember_topl` keeps every line it prints: what an `Ask` shows
    /// before its prompt and a refusal's text go to the ring.
    fn remember(&mut self, mut reply: Reply, said: &[String]) -> Reply {
        let mut lines = said.to_vec();
        if let Reply::Refused { message } = &mut reply {
            let line = (!message.is_empty()).then(|| std::mem::take(message));
            let shown = self.sift(Paged::plain(line.into_iter().collect())).lines;
            message.push_str(&shown.concat());
            lines.extend(shown);
        }
        if let Reply::Ask(prompt) = &mut reply {
            self.sift_said(&mut prompt.text, said);
        }
        self.remember_lines(&lines);
        reply
    }

    /// The lines said before a prompt pass the message types: a hidden one
    /// leaves the prompt's line.
    // C: pline.c vpline
    fn sift_said(&self, text: &mut String, said: &[String]) {
        let options = &self.world().options;
        for line in said {
            if options.message_show(line, false) == MessageShow::Hide {
                *text = text.replacen(&format!("{line}  "), "", 1);
            }
        }
    }

    fn show(&self, messages: Vec<String>) -> Reply {
        let mut observation = observe_world(self.world(), &[]);
        observation.stop_after.clone_from(&self.stop_after);
        Reply::Done {
            events: Vec::new(),
            messages,
            observation,
        }
    }

    /// The carried items, lettered, in the order of `invent()`, each named
    /// as the hero sees it (C `doname`; nothing is stored).
    pub fn inventory(&self) -> Vec<ItemChoice> {
        let w = self.world();
        let puzzling = w.puzzling_pack();
        carried_ids(w)
            .into_iter()
            .enumerate()
            .map(|(index, id)| ItemChoice {
                symbol: None,
                style: None,
                letter: w.inv_letter(id),
                index: Some(index),
                name: w.doname_with_cgender(id, puzzling.as_ref()),
            })
            .collect()
    }

    /// What C's pack holds, in the order of its letters: the gold (`$`), if
    /// she has any, and the carried items.
    // C: part of `getobj` (invent.c), sortedinvent
    pub(crate) fn pack_choices(&self) -> Vec<ItemChoice> {
        let purse = self.world().purse_name().map(|name| ItemChoice {
            symbol: None,
            style: None,
            letter: '$',
            index: None,
            name,
        });
        let mut pack: Vec<ItemChoice> = purse.into_iter().chain(self.inventory()).collect();
        pack.sort_by_key(|choice| invletter_value(choice.letter));
        pack
    }

    /// The `^P` ring: the last top lines, oldest first, at most 20. Each is
    /// what one top line showed: a step's lines packed as C `update_topl`
    /// packs them for an 80-column tty.
    pub fn messages(&self) -> Vec<String> {
        self.ring.lines()
    }

    // The error is an Ask or a Refused reply, never the large Done.
    #[allow(clippy::result_large_err)]
    fn plan(&mut self, cmd: Command, answers: &mut Answers) -> Result<Plan, Reply> {
        let act = |action| Ok(Plan::Act(action));
        match cmd {
            Command::Move(dir) => act(ActionAst::Move(dir)),
            Command::Wait => act(ActionAst::Wait),
            Command::Search => act(ActionAst::Search),
            Command::Pickup => self.pick_up(answers),
            Command::TakeOffAll => self.take_off_all(answers),
            Command::Adjust => self.adjust(answers),
            Command::Up => Ok(Plan::Act(ActionAst::Ascend)),
            Command::Down => act(ActionAst::Descend),
            Command::Pay => act(ActionAst::Pay),
            Command::Chat
            | Command::Run
            | Command::Rush
            | Command::ShiftMove(_)
            | Command::RushMove(_)
            | Command::Travel
            | Command::Retravel
            | Command::Explore
            | Command::InventoryBill => self.talk_or_travel(cmd, answers),
            Command::Zap => self.zap(answers),
            Command::Inventory => self.inventory_menu(answers),
            Command::Discoveries => self.discoveries(answers),
            Command::ClassDiscoveries => self.class_discoveries(answers),
            Command::Call | Command::Name => self.call_or_name(answers),
            Command::Annotate if !self.menu_prefix => act(ActionAst::Annotate),
            Command::Overview | Command::Annotate => self.overview(answers),
            Command::Showgold => self.show_gold(answers),
            Command::InventType => self.type_inventory(answers),
            Command::PrevMsg => Ok(Plan::Show(self.messages())),
            Command::Look => Ok(self.look()),
            Command::Glance => self.glance(answers),
            Command::WhatIs => act(ActionAst::WhatIs),
            Command::Save => self.ask_save(answers),
            Command::Quit => self.ask_quit(answers),
            Command::Disclose => self.disclose(answers),
            Command::Answer => self.ask_answer(answers),
            // `command` takes the digits (count.rs).
            Command::Count(_) => Err(refuse("")),
            cmd => self.arm(cmd, answers),
        }
    }

    // C: zap.c dozap
    #[allow(clippy::result_large_err)]
    fn zap(&self, answers: &mut Answers) -> Result<Plan, Reply> {
        self.load_allows()?;
        let ItemPick::Index(index) = ask_item(self, "zap", &ZAP, answers)? else {
            return Err(refuse(""));
        };
        let zap = |dir| {
            Plan::Act(ActionAst::ZapSelectedWand {
                item_index: index as u32,
                expected_item: None,
                dir,
                energy: ZAP_ENERGY,
            })
        };
        if wand_dir(self.world(), index) == Some(WandDir::NoDir) {
            return Ok(zap(Direction::East));
        }
        Ok(match ask_direction("zap", self.world().locale, answers)? {
            Some(dir) => zap(dir),
            None => Plan::Act(ActionAst::ZapNowhere {
                item_index: index as u32,
            }),
        })
    }
}

const ZAP: ItemQuery = ItemQuery {
    verb: "zap",
    fit: zap_ok,
    gold: Fit::Exclude,
    prompt_always: false,
    hands: Fit::Exclude,
    allow_count: false,
};

// C: zap.c zap_ok
fn zap_ok(w: &SimulationWorld, index: usize) -> Fit {
    match carried(w, index) {
        Some(item) if item.class == ItemClass::Wand => Fit::Suggest,
        _ => Fit::Exclude,
    }
}

/// C `oc_dir` of the carried wand at `index`: the catalog's, or this game's
/// for the wand of nothing.
fn wand_dir(w: &SimulationWorld, index: usize) -> Option<WandDir> {
    let item = carried(w, index)?;
    w.wand_oc_dir(w.ruleset.item(&item.name)?)
}

// C: cmd.c getdir. `None` is a cancel.
#[allow(clippy::result_large_err)]
pub(crate) fn ask_direction(
    cmd: &str,
    locale: Locale,
    answers: &mut Answers,
) -> Result<Option<Direction>, Reply> {
    ask_direction_of(cmd, Messages::in_what_direction(locale), answers)
}

/// Whether the command `cmd` ends with `ECMD_CANCEL` without a direction.
// C: lock.c doopen_indir, trap.c dountrap and zap.c dozap do not
fn getdir_cancels(cmd: &str) -> bool {
    !matches!(cmd, "open" | "untrap" | "zap")
}

/// [`ask_direction`] with C's own question.
#[allow(clippy::result_large_err)]
pub(crate) fn ask_direction_of(
    cmd: &str,
    text: &str,
    answers: &mut Answers,
) -> Result<Option<Direction>, Reply> {
    let mut answer = answers.take();
    // C: cmd.c getdir shows its help for `?` and asks again
    while matches!(answer, Some(Answer::Text(key)) if key == "?") {
        answer = answers.take();
    }
    match answer {
        None => Err(Reply::Ask(Prompt {
            id: format!("getdir:{cmd}"),
            text: text.into(),
            kind: PromptKind::Direction,
        })),
        Some(Answer::Direction(dir)) => Ok(Some(*dir)),
        Some(Answer::Cancel) => {
            answers.failed = getdir_cancels(cmd);
            Ok(None)
        }
        Some(Answer::Text(key)) => {
            answers.failed = getdir_cancels(cmd);
            // C getdir returns 0 for it as for Escape
            answers.stray = Some(key.clone());
            Ok(None)
        }
        Some(_) => Err(refuse("")),
    }
}
