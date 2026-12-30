//! The end of the game at the command API: `#quit` (C `end.c done2`), the
//! last question before climbing out (C `do.c doup`), and the disclosure
//! after any end (C `end.c disclose`, `really_done`, `topten.c topten`).
//!
//! [`Command::Disclose`](crate::Command::Disclose) is answered like any
//! command: each call replays the answers given so far and asks the next
//! question, shows the next page, or ends with [`Reply::Ended`].

use nethacked_i18n::Messages;
use nethacked_sim::calendar::yyyymmdd;
use nethacked_sim::options::PARANOID_QUIT;
use nethacked_sim::{EndHow, GameEnd, Quitting, SimulationWorld};

use crate::arms::agreed;
use crate::command::{
    refuse, Answer, EndSummary, MenuItem, MenuMode, Plan, Prompt, PromptKind, Reply,
};
use crate::endpages::{conduct_page, genocided_page, overview_page, vanquished_page};
use crate::getobj::Answers;
use crate::menus::MenuAsk;
use crate::rip::{death_text, end_window};
use crate::session::AgentSession;
use nethacked_sim::topten::TopTenEntry;

/// What the end of the game needs from outside the world: the year for the
/// tombstone, the date (yyyymmdd) for the record, and the local time (hhmmss) for
/// the dumplog, when a frontend gave one. The record itself is the engine's.
#[derive(Debug, Clone, Default)]
pub(crate) struct EndContext {
    pub year: i32,
    pub date: u32,
    pub time: Option<u32>,
}

impl EndContext {
    /// This, with what the host left out taken from the engine's time of the end.
    // C: end.c really_done, which gives one `endtime` to the stone, the dumplog and the record
    pub(crate) fn at(&self, end: &GameEnd) -> Self {
        let mut full = self.clone();
        if let (0, Some(now)) = (full.date, end.endtime) {
            full.date = u32::try_from(yyyymmdd(now)).unwrap_or(0);
            let secs = now.rem_euclid(24 * 60 * 60) as u32;
            let time = secs / 3600 * 10_000 + secs / 60 % 60 * 100 + secs % 60;
            full.time.get_or_insert(time);
        }
        if full.year == 0 {
            full.year = (full.date / 10_000) as i32;
        }
        full
    }
}

/// One DYWYPI question: its `disclose` letter and C's choices. Its page is
/// built when it is shown: the answer to one can change the next.
struct Question {
    key: char,
    choices: &'static str,
}

fn yes_no(id: &str, text: &str, choices: &str, default: char) -> Reply {
    Reply::Ask(Prompt {
        id: id.into(),
        text: text.into(),
        kind: PromptKind::yes_no(choices, Some(default)),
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
        let world = self.world_mut();
        world.set_scores(record);
        world.set_end_date(date);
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

    /// The lines C leaves at the end: the window with the stone, unless an answer stopped
    /// the disclosure, then the score list. Empty while the game goes on.
    // C: end.c really_done
    pub fn end_lines(&self, stopped: bool) -> Vec<String> {
        let Some(end) = self.world().game_end() else {
            return Vec::new();
        };
        let year = self.end_context.at(end).year;
        let mut lines = match stopped {
            true => Vec::new(),
            false => end_window(self.world(), end, year),
        };
        lines.extend(end.score_list.iter().cloned());
        lines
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
        if !stopped {
            let year = self.end_context.at(&end).year;
            page(answers, end_window(self.world(), &end, year))?;
        }
        let mut lines = end.score_list.clone();
        if lines.iter().any(|l| !l.is_empty()) {
            page(answers, std::mem::take(&mut lines))?;
        }
        if stopped {
            lines.extend([String::new(), String::new()]);
        }
        Err(Reply::Ended(EndSummary {
            how: death_text(self.world()),
            score: end.score,
            record_line: end.record_line.clone(),
            xlog_line: self.xlog_line(),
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
                (true, defquery) => match answers.take() {
                    None => {
                        let text = self.disclose_text(q.key, end);
                        // C: insight.c list_vanquished, of one kind
                        let default = match (q.key, defquery) {
                            ('v', 'a') if !q.choices.contains('a') => 'y',
                            _ => defquery,
                        };
                        let id = "yn_function:disclose";
                        return Err(yes_no(id, text, q.choices, default));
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
                // a page is made once in C and here at each answer: its tins draw as it is shown
                let shown = page(answers, self.inventory_page(false));
                if shown.is_err() {
                    self.world_mut().tins_shown(None);
                }
                shown?;
                for (bx, contents) in self.world_mut().pack_contents(false) {
                    let shown = page(answers, contents);
                    if shown.is_err() {
                        self.world_mut().tins_shown(Some(bx));
                    }
                    shown?;
                }
                return Ok(());
            }
            'a' => self.attributes_page(end),
            'v' => vanquished_page(self.world(), false),
            'g' => genocided_page(self.world(), false),
            // C: insight.c show_achievements, which the page of the conducts calls
            'c' => {
                self.world_mut().ascension_goes_last();
                conduct_page(self.world())
            }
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
                preselected: mode == self.world().options.vanq_sortmode,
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
}

/// Whether `w`'s game has ended, as the observation reports it.
pub(crate) fn game_over(w: &SimulationWorld) -> bool {
    let dead = w.arena.actors.get(w.player_id).is_none_or(|p| p.is_dead);
    w.game_end().is_some() || dead
}
