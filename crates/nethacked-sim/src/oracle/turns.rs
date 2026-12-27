//! `replay_turns`: plays the hero's commands of a trace on a world made from
//! its first block, with C's draws of each command on a tape, and compares
//! the world, when `step_player_action` returns, with the lines C wrote
//! before the next `cmd` (README, *Monster state lines*).
//!
//! The replay stops at the first difference of any kind: it does not excuse one that follows a
//! function of another card (an X1 stub). It records the first stub the failing command entered
//! (`TurnDiff::stub`), so the difference names the card that owns it; `replay_calls` is the
//! replay that excuses a difference by the stub entered before it.

use std::collections::BTreeSet;

use nethacked_core::{ActionAst, GoldUse};
use nethacked_i18n::monnam::display::{Helper, Word};
use nethacked_i18n::{Locale, Messages};

use super::calls::{DiffKind, Touched};
use super::loader::Loader;
use super::words::has_words;
use super::{Draw, Trace, TraceEvent};
use crate::options::PARANOID_PRAY;
use crate::world::SimulationWorld;

mod keys;
mod list_keys;
mod look_keys;
mod magic_keys;
mod menu_keys;
mod pages;
mod play;
mod questions;
mod replies;
mod setup;
mod way_keys;
use keys::{
    answers_after, asked_replies, cursor_moved, cursor_reply, group_action, is_answer, is_prefix,
    is_setup, picked, travel_action, travel_picking, Command,
};
use look_keys::{asks_where_to_look, describe_passed, draw_for_look, looks, pick_key, place_of};
use pages::{compared, helps_to_a_direction, shows_a_page, shows_a_passage, ATTRIBUTES};
use play::play;
use setup::{ends_at_die, looked, rerolled, set_up, told_of_her_load};
use way_keys::after_prefixes;

/// The lines after which C reads the cursor's keys.
const ASKS_A_PLACE: [fn(Locale) -> &'static str; 4] = [
    Messages::cast_where,
    Messages::jump_where,
    Messages::explosion_where,
    Messages::where_to_hit,
];

/// Whether `m` asks a teleport's square, of the hero or of her and her steed.
fn asks_where_to(m: &str) -> bool {
    let steed = m.strip_prefix("Where do you and ");
    let steed = steed.and_then(|m| m.strip_suffix(" want to be teleported?"));
    m == Messages::where_teleported(steed, Locale::En)
}

/// The first difference of a replay.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TurnDiff {
    /// The command, from 0: a group of keys (`m`, `s`) is one.
    pub command: usize,
    /// The game turn (`moves`) the command began in.
    pub turn: i64,
    /// The C `m_id` of the first monster that differs, if one does.
    pub monster: Option<u32>,
    pub kind: DiffKind,
    pub text: String,
    /// The first stub of another card the command entered before the difference (as
    /// `replay_calls` reads it with `take_entered_stubs_at`): the card that owns it owns
    /// the stop. `None`: no stub was entered, so the difference is the engine's own.
    pub stub: Option<&'static str>,
}

/// The result of [`replay_turns`].
#[derive(Debug, Clone, Default)]
pub struct TurnReport {
    /// The commands of the trace (debug commands included).
    pub commands: usize,
    /// The hero's commands played and compared.
    pub played: usize,
    /// Those that agreed in everything.
    pub agreed: usize,
    pub difference: Option<TurnDiff>,
    /// Why the replay stopped without a difference: a key the table has no
    /// action for.
    pub stopped: Option<String>,
    /// The command, from 0, in which C's debug hero outlived her death: the
    /// trace has commands after it, which are not played.
    pub outlived: Option<usize>,
    /// The C function of the command it stopped at, when the engine does not
    /// have it yet (`magic_keys`).
    pub not_ported: Option<&'static str>,
    /// The fields of the trace the engine cannot hold.
    pub skipped: BTreeSet<String>,
}

impl TurnReport {
    /// The report as text.
    pub fn summary(&self) -> String {
        let mut s = format!(
            "{} commands, {} played, {} agreed\n",
            self.commands, self.played, self.agreed
        );
        if let Some(d) = &self.difference {
            s += &format!(
                "  first difference: command {} (turn {}) monster {:?} {:?}: {}\n",
                d.command, d.turn, d.monster, d.kind, d.text
            );
        }
        if let Some(why) = &self.stopped {
            s += &format!("  stopped: {why}\n");
        }
        s + &format!("  skipped fields: {:?}\n", self.skipped)
    }
}

struct Turns {
    exp: Loader,
    actual: Option<SimulationWorld>,
    group: Vec<String>,
    draws: Vec<Draw>,
    /// The command's imagined words; `replay_words` when the trace has any.
    words: Vec<(Helper, Word)>,
    replay_words: bool,
    msgs: Vec<String>,
    touched: Touched,
    /// The `set` commands since the last command of hers: C's hero line tells of
    /// them only after the next one.
    sets: Vec<String>,
    /// The page of enlightenment is open: `^X`, a potion, a wand or a fountain.
    enlightened: bool,
    /// Where in the group the cursor's keys begin, after C asked where to teleport.
    cursor: Option<usize>,
    /// The game turn (`moves`) the group began in.
    start_turn: i64,
    report: TurnReport,
}

impl Turns {
    fn turn(&self) -> i64 {
        self.exp
            .hero
            .get("moves")
            .and_then(|v| v.as_i64())
            .unwrap_or(0)
    }

    /// C's cursor asks where to teleport and has not picked its square yet.
    fn cursor_moves(&self) -> bool {
        self.cursor.is_some_and(|from| !picked(&self.group[from..]))
    }

    /// What the cursor's `keys` say: the square they pick from where she is,
    /// or, for a teleport, the one she lands on.
    fn cursor_answer(&self, keys: &[String]) -> Option<String> {
        let start = { self.actual.as_ref() }.map(|w| magic_keys::cursor_start(w, &self.msgs));
        match start.filter(|_| !self.msgs.iter().any(|m| asks_where_to(m))) {
            Some(start) => cursor_moved(start, keys),
            None => Some(cursor_reply(&self.exp.world)),
        }
    }

    /// Notes a line of the trace, but for those of a cursor, which are the
    /// frontend's.
    fn note_line(&mut self, m: &str) {
        // C: end.c done, whose "Die?" only debug mode asks
        if self.touched.outlived || m == "OK, so you don't die." {
            self.touched.outlived = true;
            return;
        }
        // C: do_name.c namefloorobj, whose getpos names its goal only once
        let names_floor = self.group.last().is_some_and(|g| g == "pick f");
        if names_floor && self.cursor.is_none() && m.starts_with("(For instructions") {
            self.cursor = Some(self.group.len());
            return;
        }
        // C: getpos.c getpos, which a key that is none of its own ends as Escape does
        if m.starts_with("Unknown direction: ") && m.ends_with(" (aborted).") && self.cursor_moves()
        {
            self.group.push("key \\e".to_string());
            return;
        }
        if m == "Done." && self.cursor.is_some() {
            return; // C: getpos.c getpos, after that key
        }
        // the prompts of `#wizkill` and what its cursor describes
        if list_keys::slaying(&self.group) && !m.starts_with("You ") {
            return;
        }
        let travel = travel_picking(&self.group) && !self.msgs.is_empty();
        if travel || self.cursor_moves() || m.starts_with("(For instructions type a '") {
            return;
        }
        let browses = magic_keys::browses(m);
        if self.group.is_empty() && !browses {
            return;
        }
        if asks_where_to_look(m) {
            self.settle_look();
            self.cursor = Some(self.group.len());
        }
        if browses
            || asks_where_to(m)
            || m == "Move cursor to a monster:"
            || ASKS_A_PLACE.iter().any(|asks| m == asks(Locale::En))
        {
            self.cursor = Some(self.group.len());
        }
        // the frontend shows the count that is typed
        if !browses && !m.starts_with("Count: ") {
            self.msgs.push(m.to_string());
        }
    }

    /// The keys of `/`'s and `;`'s cursor become the square they picked, and the answers
    /// after it stay.
    // C: pager.c do_look, which asks for a square again and again
    fn settle_look(&mut self) {
        if let Some(from) = self.cursor.take() {
            let keys = self.group.split_off(from);
            let last = self.group.iter().rev().find_map(|g| place_of(g));
            let hero = { self.actual.as_ref() }.map(|w| w.hero_coord());
            let start = last.or(hero);
            if let (Some(start), Some(w)) = (start, self.actual.as_mut()) {
                describe_passed(w, start, &keys);
            }
            let picked = start.and_then(|start| cursor_moved(start, &keys));
            let key = keys.iter().find_map(|k| pick_key(k));
            let reply = picked.map(|at| format!("{at} {}", key.unwrap_or(".")));
            self.group.extend(reply);
            self.group.extend(answers_after(keys));
        }
    }

    /// Notes a line of a window that is a page's.
    fn note_window(&mut self, line: &str, menu: bool) {
        let line = line.trim_end();
        self.enlightened |= menu && line.ends_with(ATTRIBUTES) || helps_to_a_direction(line);
        let novel = self.draws.last().is_some_and(|d| shows_a_passage(&d.site));
        let shown = self.enlightened || novel || shows_a_page(&self.group, menu);
        if !self.touched.outlived && shown && compared(line) {
            self.msgs.push(line.to_string());
        }
    }

    /// [`Self::close`] with a command of the trace still to come: a replay
    /// that stops with nothing against it stopped at a death she outlived.
    fn close_before_more(&mut self) -> bool {
        let goes_on = self.close();
        let r = &mut self.report;
        if !goes_on && r.difference.is_none() && r.stopped.is_none() {
            r.outlived = Some(r.commands - 1);
        }
        goes_on
    }

    /// The keys of the group and the answers C's questions were given, the
    /// square of a cursor among them.
    fn take_group(&mut self) -> (Vec<String>, Vec<String>) {
        if looks(&self.group) {
            self.settle_look();
        }
        let mut group = std::mem::take(&mut self.group);
        self.enlightened = false;
        // C: wizcmds.c wiz_kill, whose first square is her own
        let kills_herself = ["ext wizkill", "line yes"].map(|k| group.iter().any(|g| g == k));
        if kills_herself == [true; 2] {
            self.cursor = None;
            group.retain(|g| g != "key .");
            self.msgs
                .retain(|m| !m.ends_with(" monster to slay:") && !m.ends_with(" to a monster:"));
        }
        let mut replies = asked_replies(&group);
        if let Some(from) = self.cursor.take() {
            let keys = group.split_off(from);
            replies.extend(self.cursor_answer(&keys));
            replies.extend(answers_after(keys));
        }
        (group, replies)
    }

    /// Notes what C said or drew at `e`, an event that changes no state.
    fn note_event(&mut self, e: &TraceEvent) {
        // moving the cursor draws in C, which describes each square (`autodescribe`)
        let moves = looks(&self.group) && self.cursor_moves();
        let playing = !self.group.is_empty() && !self.touched.outlived && !moves;
        match e {
            TraceEvent::Rng(d) if playing => self.draws.push(d.clone()),
            TraceEvent::Win(m) => self.note_window(m, false),
            TraceEvent::Menu(m) => self.note_window(m, true),
            TraceEvent::Msg(m) => self.note_line(m),
            TraceEvent::File(name) if playing => self.msgs.push(format!("file {name}")),
            TraceEvent::Ask(q) if playing => self.touched.asks.push(q.clone()),
            TraceEvent::History(text) if playing => self.msgs.push(format!("history {text}")),
            TraceEvent::Word(helper, word) if playing => self.words.push((*helper, word.clone())),
            _ => {}
        }
    }

    /// The group makes the world and is no command: her kit made again, or the set-up, whose
    /// draws and messages are not a command's.
    fn close_before_play(&mut self, rerolls: bool, group: Vec<String>, draws: Vec<Draw>) {
        self.exp.end_group();
        self.actual = Some(if rerolls {
            rerolled(&self.exp.world, &group, &draws)
        } else {
            let group = with_all_sets(&mut self.sets, group);
            self.touched = Touched::default();
            self.words.clear();
            set_up(&self.exp.world, &group, draws)
        });
    }

    /// The group is over: play it and compare.
    fn close(&mut self) -> bool {
        if self.group.is_empty() {
            return true;
        }
        let (command, turn) = (self.report.commands, self.start_turn);
        self.report.commands += 1;
        let (group, mut replies) = self.take_group();
        let actual = self.actual.get_or_insert_with(|| looked(&self.exp.world));
        let draws = std::mem::take(&mut self.draws);
        let msgs = std::mem::take(&mut self.msgs);
        // answers alone, before the first command: "Reroll this character?"
        let rerolls = self.report.played == 0 && group.iter().all(|g| g.starts_with("yn "));
        if rerolls || group.iter().any(|g| is_setup(g)) {
            self.close_before_play(rerolls, group, draws);
            return true;
        }
        self.sets.clear();
        let words = std::mem::take(&mut self.words);
        if self.replay_words {
            actual.display.replay_words(words);
        }
        let travel = travel_action(&group, &self.exp.world).map(|a| (Command::Act(a), 0));
        let travels = travel.is_some();
        let found = travel.map_or_else(|| group_action(&group, actual), Ok);
        let Some((action, count)) = playable(&mut self.report, command, found) else {
            return false;
        };
        drop_object_answer(&action, actual, &mut replies);
        self.report.played += 1;
        self.exp.end_group(); // the monsters of a new level
        draw_for_look(&group, actual, &self.exp);
        let (action, forced) = after_prefixes(&group, action, travels);
        let found = play(
            actual,
            (action, &replies),
            (count, forced),
            draws,
            &msgs,
            &self.exp,
            &self.touched,
        );
        let outlived = std::mem::take(&mut self.touched).outlived;
        let Some((monster, kind, text, stub)) = found else {
            self.report.agreed += 1;
            return !outlived;
        };
        self.report.difference = Some(TurnDiff {
            command,
            turn,
            monster,
            kind,
            text,
            stub,
        });
        false
    }
}

/// The first answer of `e` named the object, unless she was asked about the floor.
fn drop_object_answer(action: &Command, world: &SimulationWorld, replies: &mut Vec<String>) {
    let taken = match action {
        Command::Act(
            ActionAst::Eat(_) | ActionAst::ItemMenu(_) | ActionAst::Gold(GoldUse::Menu),
        ) => true,
        // the client's "Are you sure you want to pray?"
        Command::Act(ActionAst::Pray) => world.paranoid(PARANOID_PRAY),
        _ => false,
    };
    if taken && !replies.is_empty() {
        replies.remove(0);
    }
}

/// The command to play, or why the replay stops at it: a key with no action,
/// or a command the engine does not have.
fn playable(
    report: &mut TurnReport,
    command: usize,
    found: Result<(Command, u32), String>,
) -> Option<(Command, u32)> {
    let why = match found {
        Ok((Command::NotPorted(function, card), _)) => {
            report.not_ported = Some(function);
            format!("{function} is not ported ({card})")
        }
        Ok(a) => return Some(a),
        Err(e) => e,
    };
    report.stopped = Some(format!("command {command}: {why}"));
    None
}

/// Plays the hero's commands of the trace and compares the world after each
/// with the lines C wrote before the next `cmd`. It stops at the first
/// difference, which it reports with its command, turn and monster.
///
/// The world follows C's lines for the driver's own commands (`mkmon`,
/// `monset`, `hungry`). The table of keys has the moves, `F`, `m`, `G` and `g` with a
/// direction, the shifted directions, `_` with its cursor's keys, `s`, `.`, `<`, `>`, `,`,
/// `:`, `i`, `^V` to the Astral Plane, `#` with `chat`, `force` and `untrap`, `o`, `c`, `p`, `D` with the coins alone, the item commands of
/// `item_action` and the commands of magic (`magic_keys`); another key stops the replay (`stopped`).
///
/// # Panics
///
/// Never for a panic of the engine: that is a difference. It panics if a state
/// line of the trace does not parse.
pub fn replay_turns(t: &Trace) -> TurnReport {
    replay_turns_from(t, |_| {})
}

/// [`replay_turns`] of a world that `prepare` completes before the first
/// command, with what the trace's scenario made and no line of it tells: the
/// buried objects of the level.
pub fn replay_turns_from(t: &Trace, prepare: impl Fn(&mut SimulationWorld)) -> TurnReport {
    let mut s = Turns {
        exp: Loader::new(t),
        actual: None,
        group: Vec::new(),
        draws: Vec::new(),
        words: Vec::new(),
        replay_words: has_words(t),
        msgs: Vec::new(),
        touched: Touched::default(),
        sets: Vec::new(),
        enlightened: false,
        cursor: None,
        start_turn: 0,
        report: TurnReport::default(),
    };
    for e in &t.events {
        if let TraceEvent::Cmd(c) = e {
            let last_key = s.group.last().and_then(|g| g.strip_prefix("key "));
            let last_is_prefix = last_key.is_some_and(is_prefix);
            let picking =
                travel_picking(&s.group) || s.cursor_moves() || list_keys::slaying(&s.group);
            if !is_answer(c) && !last_is_prefix && !picking && !s.close_before_more() {
                break;
            }
            if s.group.is_empty() {
                // the lines of the block so far are the world before the
                // command: its new monsters are on the map now (T2)
                s.exp.end_group();
                if s.actual.is_none() {
                    // the trace does not name `u.urooms`: they are those of her square
                    s.exp.world.hero_stands_in_rooms();
                    super::deeds::arrive(&mut s.exp.world, t);
                    super::deeds::lost(&mut s.exp.world, t);
                    told_of_her_load(&mut s.exp.world);
                    prepare(s.actual.insert(s.exp.world.clone()));
                    s.actual = s.actual.as_ref().map(looked);
                }
                s.start_turn = s.turn();
                s.touched = Touched::default();
            }
            s.group.push(c.clone());
            continue;
        }
        match s.exp.apply_event(e) {
            Some(line) => s.touched.note(&line),
            None => s.note_event(e),
        }
    }
    if s.report.difference.is_none() && s.report.stopped.is_none() {
        s.touched.outlived |= ends_at_die(t);
        s.touched.unfinished = match t.events.last() {
            Some(TraceEvent::Ask(q)) => Some(q.clone()),
            _ => None,
        };
        s.close();
    }
    s.report.skipped = s.exp.skipped.clone();
    s.report
}

/// The lines of the driver, with every `set` since the last command, which
/// `sets` keeps: the world is made anew for each group.
fn with_all_sets(sets: &mut Vec<String>, group: Vec<String>) -> Vec<String> {
    let (new, mut group): (Vec<_>, Vec<_>) = group.into_iter().partition(|g| g.starts_with("set "));
    sets.extend(new);
    group.extend(sets.iter().cloned());
    group
}
