//! The commands `/` and `;` (C pager.c `do_look`, `dowhatis`, `doquickwhatis`). They pass no
//! time. A far look at an object draws as C does: the map may show a type that no object there
//! has, and C makes one for its name.
//!
//! Moving the cursor is the frontend's, and never draws: only the square she picks does, also
//! under `autodescribe` (a decided difference).

use nethacked_arena::ItemId;
use nethacked_core::ast::PickKey;
use nethacked_i18n::Messages;
use nethacked_types::Coord;

use crate::cmdq::{Cq, Queued};
use crate::events::GameEvent;
use crate::naming::mungspaces;
use crate::question::{
    AskForm, PendingQuestion, PositionPurpose, PositionQuestion, QuestionRow, Said, Then,
};
use crate::world::{say, SimulationWorld};

/// The rows of `/`'s menu in C's order, each with its letter and the group accelerator that it
/// has where the letter is its own. The first three are there for a hero who is swallowed or
/// hallucinates.
const LOOK_ROWS: [(char, Option<char>); 11] = [
    ('/', Some('y')),
    ('i', None),
    ('?', Some('n')),
    ('m', None),
    ('M', None),
    ('o', None),
    ('O', None),
    ('t', Some('^')),
    ('T', Some('"')),
    ('e', Some('`')),
    ('E', Some('|')),
];

/// What picks a row of `/`'s menu besides its letter, with `lootabc` its usual letter.
// C: part of pager.c do_look
fn group_of(pick: char, plain: Option<char>, lootabc: bool) -> Option<char> {
    match (lootabc, pick) {
        (false, _) => plain,
        (true, 'e') => None, // [don't use 'e' as lootabc group accelerator]
        (true, 't') => Some('^'),
        (true, 'T') => Some('"'),
        (true, pick) => Some(pick),
    }
}

impl SimulationWorld {
    /// `/`: what to look at comes from the command queue or from a menu.
    // C: pager.c dowhatis, do_look
    pub(crate) fn dowhatis(&mut self, events: &mut Vec<GameEvent>) {
        let queue = &mut self.moveloop.queue;
        let q = if queue.in_doagain {
            Cq::Repeat
        } else {
            Cq::Canned
        };
        match queue.peek(q).cloned() {
            // the answers of a command that `^A` repeats go to its questions
            None | Some(Queued::Reply(_)) => self.ask_look(),
            Some(Queued::Key(choice)) => {
                queue.pop();
                self.look_choice(choice, events);
            }
            Some(_) => {
                queue.pop();
                self.cmdq_clear(Cq::Canned);
            }
        }
    }

    /// The menu of `/`.
    // C: part of pager.c do_look
    fn ask_look(&mut self) {
        let loc = self.locale;
        let lootabc = self.options.lootabc;
        let all = !self.plight.uswallow && !self.hallucination();
        let shown = &LOOK_ROWS[..if all { LOOK_ROWS.len() } else { 3 }];
        let rows = shown
            .iter()
            .zip('a'..)
            .map(|(&(pick, _), abc)| QuestionRow {
                item: ItemId::default(),
                letter: if lootabc { abc } else { pick },
                text: Messages::look_row(pick, loc).into(),
            });
        let form = AskForm::Menu {
            rows: rows.collect(),
            heads: all.then(|| (3, String::new())).into_iter().collect(),
        };
        let picks = shown.iter();
        let picks = picks.map(|&(pick, plain)| (pick, group_of(pick, plain, lootabc)));
        let then = Then::LookMenu {
            picks: picks.collect(),
        };
        self.ask(Messages::look_menu_title(loc).into(), form, then);
    }

    /// The row picked from `/`'s menu.
    pub(crate) fn look_picked(
        &mut self,
        picks: &[(char, Option<char>)],
        said: Said,
        events: &mut Vec<GameEvent>,
    ) {
        let Said::Picks(rows) = said else {
            return;
        };
        if let Some(&(pick, _)) = rows.first().and_then(|&(row, _)| picks.get(row)) {
            self.look_choice(pick, events);
        }
    }

    // C: part of pager.c do_look, dowhatiscmd
    fn look_choice(&mut self, choice: char, events: &mut Vec<GameEvent>) {
        match choice {
            'y' | '/' => {
                let long = self.options.verbose;
                self.ask_what_to_look_at(self.hero_coord(), long, false, events);
            }
            'i' => self.ask_look_item(events),
            '?' => {
                let prompt = Messages::specify_what(self.locale).to_string();
                self.ask(prompt, AskForm::Line, Then::LookWord);
            }
            'm' => self.look_all(true, true, events),
            'M' => self.look_all(false, true, events),
            'o' => self.look_all(true, false, events),
            'O' => self.look_all(false, false, events),
            't' => self.look_traps(true, events),
            'T' => self.look_traps(false, events),
            'e' => self.look_engrs(true, events),
            'E' => self.look_engrs(false, events),
            _ => {}
        }
    }

    /// The pack, to look one of its objects up.
    // C: part of pager.c do_look, display_inventory
    fn ask_look_item(&mut self, events: &mut Vec<GameEvent>) {
        let rows = self.pack_rows();
        if rows.is_empty() {
            return say(events, Messages::not_carrying_anything(self.locale));
        }
        let form = AskForm::Menu {
            rows,
            heads: Vec::new(),
        };
        let prompt = Messages::look_menu_title(self.locale).to_string();
        self.ask(prompt, form, Then::LookItem);
    }

    /// The object picked from the pack.
    // C: part of pager.c do_look
    pub(crate) fn look_item_picked(&mut self, said: Said, events: &mut Vec<GameEvent>) {
        let Said::Picks(picks) = said else {
            return;
        };
        let pack = self.invent();
        if let Some(&obj) = picks.first().and_then(|&(row, _)| pack.get(row)) {
            let name = self.name_to_look_up(obj);
            self.checkfile_typed(&name, events);
        }
    }

    /// The word typed at "Specify what?": one character is a symbol of the map.
    // C: part of pager.c do_look
    pub(crate) fn look_word_typed(&mut self, said: Said, events: &mut Vec<GameEvent>) {
        let Said::Line(line) = said else {
            return;
        };
        // keep single space as-is
        let word = match line.as_str() {
            " " => line,
            _ => mungspaces(&line),
        };
        let mut chars = word.chars();
        match (chars.next(), chars.next()) {
            (None | Some('\u{1b}'), _) => {}
            (Some(_), Some(_)) => self.checkfile_typed(&word, events),
            (Some(sym), None) => {
                let found = self.describe_symbol(sym);
                say(events, &found.line);
                if let Some(name) = found.one.filter(|_| self.options.help) {
                    self.tell_more((&name, false), false, None, events);
                }
            }
        }
    }

    /// `;`: the square is `at`, or the player is asked for it.
    // C: pager.c doquickwhatis
    pub(crate) fn doquickwhatis(&mut self, at: Option<Coord>, events: &mut Vec<GameEvent>) {
        match at {
            Some(at) => {
                let line = self.screen_description(at);
                say(events, &line);
            }
            None => self.ask_what_to_look_at(self.hero_coord(), false, true, events),
        }
    }

    /// Asks where to look, from the square `from` on; the `long` question comes once.
    // C: part of pager.c do_look, getpos
    pub(super) fn ask_what_to_look_at(
        &mut self,
        from: Coord,
        long: bool,
        quick: bool,
        events: &mut Vec<GameEvent>,
    ) {
        let prompt = Messages::pick_location(long, self.locale).to_string();
        say(events, &prompt);
        self.pending = Some(PendingQuestion::Position(PositionQuestion {
            prompt,
            purpose: PositionPurpose::Look { quick },
            from,
            spent: 0,
        }));
    }

    /// What she looked at: `;`, and `/` picked with `;`, end there; `,` only asks for no text;
    /// `:` shows the text at once.
    // C: part of pager.c do_look
    pub(crate) fn look_at_picked(&mut self, at: Coord, quick: bool, events: &mut Vec<GameEvent>) {
        let ans = self.move_ctx.picked;
        let found = self.describe_square(at);
        say(events, &found.line);
        let again = !quick && ans != PickKey::Once;
        let verbose = ans == PickKey::Verbose;
        let more = verbose || (ans == PickKey::Traditional && self.options.help && !quick);
        if let Some(name) = found.one.filter(|_| more) {
            let from = again.then_some(at);
            if self.tell_more((&name, found.orc), verbose, from, events) {
                return;
            }
        }
        if again {
            self.ask_what_to_look_at(at, false, false, events);
        }
    }
}
