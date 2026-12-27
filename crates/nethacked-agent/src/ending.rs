//! The end of the game at the command API: `#quit` (C `end.c done2`), the
//! last question before climbing out (C `do.c doup`), and the disclosure
//! after any end (C `end.c disclose`, `really_done`, `topten.c topten`).
//!
//! [`Command::Disclose`](crate::Command::Disclose) is answered like any
//! command: each call replays the answers given so far and asks the next
//! question, shows the next page, or ends with [`Reply::Ended`].

use nethacked_data::roles::race_stats;
use nethacked_i18n::Messages;
use nethacked_sim::options::PARANOID_QUIT;
use nethacked_sim::{is_fake_amulet, is_real_amulet, EndHow, GameEnd, Quitting, SimulationWorld};
use nethacked_types::{Alignment, Locale};

use crate::arms::agreed;
use crate::command::{
    refuse, Answer, EndSummary, MenuItem, MenuMode, Plan, Prompt, PromptKind, Reply,
};
use crate::endpages::{conduct_page, genocided_page, overview_page, vanquished_page};
use crate::getobj::Answers;
use crate::menus::MenuAsk;
use crate::rip::{death_text, dnum, end_window, hero_name, is_female};
use crate::session::AgentSession;
use crate::topten::{rank, record_line, score_page, TopTenEntry};
use nethacked_sim::topten::DTHSZ;

/// What the end of the game needs from outside the world: the year for the
/// tombstone, the date (yyyymmdd) for the record, and the local time (hhmmss) for
/// the dumplog, when a frontend gave one. The record itself is the engine's.
#[derive(Debug, Clone, Default)]
pub(crate) struct EndContext {
    pub year: i32,
    pub date: u32,
    pub time: Option<u32>,
}

/// One DYWYPI question: its `disclose` letter and C's choices. Its page is
/// built when it is shown: the answer to one can change the next.
struct Question {
    key: char,
    choices: &'static str,
}

fn yes_no(id: &str, text: &str, choices: &str) -> Reply {
    Reply::Ask(Prompt {
        id: id.into(),
        text: text.into(),
        kind: PromptKind::YesNo {
            choices: choices.into(),
        },
    })
}

/// A text window: any answer goes on past it.
#[allow(clippy::result_large_err)]
fn page(answers: &mut Answers, lines: Vec<String>) -> Result<(), Reply> {
    if lines.is_empty() || answers.take().is_some() {
        return Ok(());
    }
    Err(Reply::Ask(Prompt {
        id: "display_nhwindow:disclose".into(),
        text: String::new(),
        kind: PromptKind::Page { lines },
    }))
}

impl AgentSession {
    /// The year on the tombstone, the date (yyyymmdd) the record keeps and
    /// the record (C's `record` file) the score list is ranked against.
    pub fn set_end_context(&mut self, year: i32, date: u32, record: Vec<TopTenEntry>) {
        let time = self.end_context.time;
        self.end_context = EndContext { year, date, time };
        self.world_mut().set_scores(record);
    }

    /// The local time the game ended, as C `hhmmss()` gives it: 142305 is
    /// 14:23:05. The dumplog writes it after the date ("ended 2026-12-11
    /// 14:23:05."). Without a call, or with a time no clock shows, the
    /// dumplog keeps the date alone.
    pub fn set_end_time(&mut self, hhmmss: u32) {
        let (h, m, s) = (hhmmss / 10_000, hhmmss / 100 % 100, hhmmss % 100);
        // C: struct tm's tm_sec goes to 60 for a leap second
        let valid = h < 24 && m < 60 && s <= 60;
        self.end_context.time = valid.then_some(hhmmss);
    }

    /// The questions of `#quit`; a no still ends a count and her sleep.
    // C: end.c done2
    #[allow(clippy::result_large_err)]
    pub(crate) fn ask_quit(&mut self, answers: &mut Answers) -> Result<Plan, Reply> {
        let w = self.world();
        if w.game_end().is_some() {
            return Err(refuse(""));
        }
        if w.quit_leaves_tutorial() {
            match agreed(w, "quit", Messages::leave_tutorial, false, answers) {
                Ok(()) => return Ok(Plan::Quit(Quitting::BackToPlay)),
                Err(Reply::Refused { .. }) => {}
                Err(ask) => return Err(ask),
            }
        }
        let whole = w.paranoid(PARANOID_QUIT);
        let agreed = agreed(w, "quit", Messages::really_quit, whole, answers);
        if matches!(agreed, Err(Reply::Refused { .. })) {
            self.world_mut().done2(Quitting::No);
        }
        agreed.map(|()| Plan::Quit(Quitting::Yes))
    }

    /// `#quit` as she `said`: the game ends where it stands, or she leaves the tutorial.
    // C: end.c done2
    pub(crate) fn quit(&mut self, said: Quitting) -> Reply {
        let events = self.world_mut().done2(said);
        self.set_last_events(events);
        let messages = self.said();
        self.remember_lines(&messages);
        Reply::Done {
            events: self.last_events.clone(),
            messages,
            observation: self.get_observation(),
        }
    }

    // C: end.c disclose, then really_done's end window and topten
    #[allow(clippy::result_large_err)]
    pub(crate) fn disclose(&mut self, answers: &mut Answers) -> Result<Plan, Reply> {
        let Some(end) = self.world().game_end().cloned() else {
            return Err(refuse(""));
        };
        let stopped = self.disclosed_all(&end, answers)?;
        // the second half runs once, after the last answer
        let events = self.world_mut().finish_end(stopped);
        if !events.is_empty() {
            self.set_last_events(events);
            let messages = self.said();
            self.remember_lines(&messages);
        }
        let end = self.world().game_end().cloned().unwrap_or(end);
        let t0 = self.entry(&end);
        if !stopped {
            let year = self.end_context.year;
            page(answers, end_window(self.world(), &end, year))?;
        }
        let mut lines = self.score_lines(&t0, &end, stopped);
        if lines.iter().any(|l| !l.is_empty()) {
            page(answers, std::mem::take(&mut lines))?;
        }
        if stopped {
            lines.extend([String::new(), String::new()]);
        }
        Err(Reply::Ended(EndSummary {
            how: death_text(self.world()),
            score: end.score,
            record_line: record_line(&t0),
            dumplog: self.dumplog(&end),
            lines,
        }))
    }

    /// The questions and the pages, up to the answer that ends them: whether one did (C
    /// `done_stopprint`).
    // C: end.c disclose
    #[allow(clippy::result_large_err)]
    fn disclosed_all(&mut self, end: &GameEnd, answers: &mut Answers) -> Result<bool, Reply> {
        for q in self.questions() {
            let c = match self.world().should_query_disclose_option(q.key) {
                (false, answer) => answer,
                (true, _) => match answers.take() {
                    None => {
                        let text = self.disclose_text(q.key, end);
                        return Err(yes_no("yn_function:disclose", text, q.choices));
                    }
                    Some(Answer::YesNo(c))
                        if q.choices.contains(*c) || (*c == 'a' && matches!(q.key, 'v' | 'g')) =>
                    {
                        *c
                    }
                    Some(Answer::Cancel) => 'q',
                    Some(_) => return Err(refuse("")),
                },
            };
            if c == 'q' {
                return Ok(true);
            }
            if c == 'y' || (c == 'a' && matches!(q.key, 'v' | 'g')) {
                self.disclosed(&q, c, end, answers)?;
            }
        }
        Ok(false)
    }

    /// The question `key` in words.
    // C: end.c disclose; insight.c list_vanquished, list_genocided
    fn disclose_text(&self, key: char, end: &GameEnd) -> &'static str {
        let w = self.world();
        let loc = w.locale;
        match key {
            'i' if end.taken => Messages::what_you_had(end.how == EndHow::Quit, loc),
            'g' => Messages::genocided_question(w.num_genocides() > 0, w.num_extinct() > 0, loc),
            'c' => Messages::conduct_question(w.count_achievements() > 0, loc),
            key => Messages::disclose_question(key, loc),
        }
    }

    /// The score list as `topten` prints it; an answer that `stopped` the disclosure leaves
    /// out the list itself.
    // C: topten.c topten
    fn score_lines(&self, t0: &TopTenEntry, end: &GameEnd, stopped: bool) -> Vec<String> {
        let ranking = rank(self.world().scores(), t0);
        score_page(&ranking, t0, (end.score, stopped), self.world().locale)
    }

    /// The page of `q`, answered `c`. An `a` picks the order of the list
    /// first, where it has two types or more; its escape leaves the list out.
    // C: insight.c list_vanquished, list_genocided
    #[allow(clippy::result_large_err)]
    fn disclosed(
        &mut self,
        q: &Question,
        c: char,
        end: &GameEnd,
        answers: &mut Answers,
    ) -> Result<(), Reply> {
        let sorted = c == 'a' && q.choices.contains('a');
        if sorted && !self.order_picked(q.key == 'v', answers)? {
            return Ok(());
        }
        let lines = match q.key {
            'i' => {
                page(answers, self.inventory_page(false))?;
                for contents in self.world_mut().pack_contents(false) {
                    page(answers, contents)?;
                }
                return Ok(());
            }
            'a' => self.attributes_page(end),
            'v' => vanquished_page(self.world(), false),
            'g' => genocided_page(self.world(), false),
            'c' => conduct_page(self.world()),
            _ => overview_page(self.world_mut(), end),
        };
        page(answers, lines)
    }

    /// The menu of the orders of the vanquished and the genocided, which share
    /// the one she picks; false when she escaped it.
    // C: insight.c set_vanq_order
    #[allow(clippy::result_large_err)]
    fn order_picked(&mut self, for_vanq: bool, answers: &mut Answers) -> Result<bool, Reply> {
        let (title, orders) = self.world().vanq_order_menu(for_vanq);
        let row = |(mode, letter, text): (u8, char, &str)| {
            let item = MenuItem {
                text: text.into(),
                keys: letter.into(),
                ..Default::default()
            };
            (Some(mode), item)
        };
        let menu = MenuAsk {
            id: "disclose",
            title: title.into(),
            how: MenuMode::One,
        };
        let picked = menu.select(orders.into_iter().map(row).collect(), answers)?;
        // a menu closed without a pick keeps the order
        if let Some((mode, _)) = picked.as_ref().and_then(|rows| rows.first()) {
            self.world_mut()
                .set_option(&format!("sortvanquished:{mode}"));
        }
        Ok(picked.is_some())
    }

    /// C `disclose`'s questions, in C's order; the vanquished and genocided
    /// ones only when there is something to list.
    fn questions(&self) -> Vec<Question> {
        let w = self.world();
        let q = |key, choices| Question { key, choices };
        let mut out = Vec::new();
        if !self.inventory_page(false).is_empty() {
            out.push(q('i', "ynq"));
        }
        out.push(q('a', "ynq"));
        let vanquished = w.vanquished();
        if !vanquished.is_empty() {
            let choices = if vanquished.len() > 1 { "ynaq" } else { "ynq" };
            out.push(q('v', choices));
        }
        let gone = w.num_genocides() + w.num_extinct();
        if gone > 0 {
            let choices = if gone > 1 { "ynaq" } else { "ynq" };
            out.push(q('g', choices));
        }
        out.push(q('c', "ynq"));
        out.push(q('o', "ynq"));
        out
    }

    /// C `display_inventory` at the end: the rows of the menu, the class
    /// headings and each object as `a - doname`. `dump` is the dumplog's
    /// shape (C `dump_add_menu`: " heading", "  a - object", a blank line).
    pub(crate) fn inventory_page(&self, dump: bool) -> Vec<String> {
        let rows = self.inventory_rows();
        let (head, item) = if dump { (" ", "  ") } else { ("", "") };
        let mut lines: Vec<String> = rows
            .iter()
            .map(|r| match &r.letter {
                Some(letter) if !r.heading => format!("{item}{letter} - {}", r.text),
                _ => format!("{head}{}", r.text),
            })
            .collect();
        if dump && !lines.is_empty() {
            lines.push(String::new());
        }
        lines
    }

    // C: topten.c topten (the new entry, t0)
    fn entry(&self, end: &GameEnd) -> TopTenEntry {
        let w = self.world();
        let hero = w.arena.actors.get(w.player_id);
        let (hp, maxhp) = w.uhp();
        let code = |s: &str| {
            let mut c = s.chars();
            let head = c.next().map(|h| h.to_ascii_uppercase());
            head.into_iter().chain(c.take(2)).collect::<String>()
        };
        let align = match hero.map(|p| p.alignment) {
            Some(Alignment::Lawful) => "Law",
            Some(Alignment::Chaotic) => "Cha",
            _ => "Neu",
        };
        let date = i64::from(self.end_context.date);
        // C `ubirthday`, when the host gave the time the game began
        let born = w.progress.history.birthday;
        let born = born.map_or(date, nethacked_sim::calendar::yyyymmdd);
        TopTenEntry {
            version: [5, 0, 0],
            points: end.score,
            deathdnum: w.ending.outside.map_or(dnum(w.current_branch), |_| 0),
            deathlev: end.depth,
            maxlvl: end.maxlvl,
            hp,
            maxhp,
            deaths: i32::try_from(w.ending.umortality).unwrap_or(i32::MAX),
            deathdate: date,
            birthdate: born,
            uid: 0,
            plrole: code(w.role_name()),
            plrace: code(race_stats(w.hero_race).noun),
            plgend: if is_female(w) { "Fem" } else { "Mal" }.into(),
            plalign: align.into(),
            name: hero_name(w).chars().take(10).collect(),
            death: record_death(w, end),
        }
    }
}

// C: topten.c topten (t0->death): formatkiller(..., TRUE) on the killer
// name really_done has noted the Amulet on. The record keeps C's English.
fn record_death(w: &SimulationWorld, end: &GameEnd) -> String {
    let mut killer = end.killer.clone();
    killer.name.push_str(amulet_note(w, end.how));
    w.formatkiller(&killer, end.how, DTHSZ + 1, Locale::En)
}

/// The Amulet she has, or after an escape: from the Astral Plane, where she offered it to the
/// wrong god, or with a fake one.
// C: end.c really_done
fn amulet_note(w: &SimulationWorld, how: EndHow) -> &'static str {
    let ids = w.invent();
    let carried: Vec<_> = ids.iter().filter_map(|id| w.arena.items.get(*id)).collect();
    if carried.iter().any(|it| is_real_amulet(it)) {
        " (with the Amulet)"
    } else if how == EndHow::Escaped && w.u_uz() == w.dungeon.topology.astral_level {
        " (in celestial disgrace)"
    } else if how == EndHow::Escaped && carried.iter().any(|it| is_fake_amulet(it)) {
        " (with a fake Amulet)"
    } else {
        ""
    }
}

/// Whether `w`'s game has ended, as the observation reports it.
pub(crate) fn game_over(w: &SimulationWorld) -> bool {
    let dead = w.arena.actors.get(w.player_id).is_none_or(|p| p.is_dead);
    w.game_end().is_some() || dead
}
