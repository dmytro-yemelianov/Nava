//! The cursor of a question for a square: what each of its keys does. A frontend holds one
//! [`GetposCursor`] per question, gives it the keys and draws what comes back.
// C: getpos.c getpos

use nethacked_core::ast::PickKey;
use nethacked_data::symbols::{cmap, MAP_SYMS};
use nethacked_i18n::{GetposGoal, GetposLine, Messages};
use nethacked_sim::GetposAsk;
use nethacked_sim::{truncate_to_map, visctrl, Coord, Gfilter, Gloc, SimulationWorld, Within};

use crate::arms::stacks::ESC;
use crate::command::{Answer, Command, MenuMode, Prompt, Reply};
use crate::keymap::command_for_key;
use crate::menus::{auto_line, MenuAsk};
use crate::screen::{Cell, CellKind};
use crate::session::AgentSession;

/// The keys that end the cursor with the square under it.
// C: getpos.c pick_chars_def
const PICKS: [(char, PickKey); 4] = [
    ('.', PickKey::Traditional),
    (',', PickKey::Quick),
    (';', PickKey::Once),
    (':', PickKey::Verbose),
];

/// C's keys that leave a question.
// C: decl.c quitchars
const QUITCHARS: [char; 4] = [' ', '\r', '\n', ESC];
/// `^R` draws the screen anew.
const REDRAW: char = '\x12';

/// The pairs of C's keys, the next one in the small letter (cmd.c `getpos.*`).
const KEYS: [(char, Gloc); 6] = [
    ('m', Gloc::Mons),
    ('o', Gloc::Objs),
    ('d', Gloc::Door),
    ('x', Gloc::Explore),
    ('a', Gloc::Interesting),
    ('z', Gloc::Valid),
];

/// How the squares a question takes are marked (C `getpos_hilite_state`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub enum MarkStyle {
    /// The background colour of the square (`bgcolors`, C's default).
    Background,
    /// C's `S_goodpos` symbol over the square, after `$`.
    Symbol,
    /// Not marked, after `$` again.
    Hidden,
}

impl MarkStyle {
    // C: getpos.c getpos_toggle_hilite_state
    fn next(self) -> Self {
        match self {
            Self::Background => Self::Hidden,
            Self::Hidden => Self::Symbol,
            Self::Symbol => Self::Background,
        }
    }
}

/// The squares of one kind and the one the cursor was on last.
#[derive(Debug, Clone)]
struct Found {
    squares: Vec<Coord>,
    at: usize,
}

/// What a key of the cursor came to.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct CursorStep {
    /// Where the cursor is now.
    pub at: Coord,
    /// What the line over the map is now; `None`: what it was.
    pub top: Option<Vec<String>>,
    /// A window to show, over which the cursor waits.
    pub page: Option<Vec<String>>,
    /// A menu to ask; its answer goes to [`GetposCursor::menu_picked`].
    pub menu: Option<Prompt>,
    /// The cursor is done: the answer to the question that opened it.
    pub end: Option<Answer>,
}

#[derive(Debug, Clone)]
pub struct GetposCursor {
    ask: GetposAsk,
    at: Coord,
    lists: [Option<Found>; 6],
    /// The rows of the menu that is open.
    menu: Vec<Coord>,
    /// The question takes some squares only.
    valid: bool,
    marked: Vec<Coord>,
    style: MarkStyle,
    /// The way of the last key that moved (C `u.dx`, `u.dy`).
    way: (i32, i32),
    /// `G` or `g` was typed: the next way is a fast one.
    fast: bool,
    /// A line was said that no description may replace (C `msg_given`).
    said: bool,
    /// A look about the map describes whatever the option says.
    browse: Option<bool>,
}

impl Default for GetposCursor {
    fn default() -> Self {
        Self {
            ask: GetposAsk::default(),
            at: Coord::new_unchecked(1, 0),
            lists: Default::default(),
            menu: Vec::new(),
            valid: false,
            marked: Vec::new(),
            style: MarkStyle::Background,
            way: (0, 0),
            fast: false,
            said: true,
            browse: None,
        }
    }
}

/// C's mark of a square that the question takes (defsym.h `S_goodpos`, `HI_ZAP`).
pub fn goodpos_cell() -> Cell {
    let row = &MAP_SYMS[cmap::S_goodpos];
    Cell {
        ch: row.symbol,
        kind: CellKind::Zap,
        color: row.color,
        pet: false,
    }
}

/// What the question `text` of the prompt `prompt_id` asks for.
// C: getpos.c getpos, its arguments; the callers in cmd.c, pager.c, do_name.c, detect.c
fn asked(session: &AgentSession, prompt_id: &str, text: &str) -> GetposAsk {
    let world = session.world();
    let locale = world.locale;
    let goal = session.cursor_goal(prompt_id);
    let named = goal.map(|g| g.text(locale));
    let named = named.or_else(|| Messages::cursor_goal(text, locale));
    GetposAsk {
        goal: named.unwrap_or(text).to_string(),
        look: goal == Some(GetposGoal::Location),
        monster: false, // the debug mode's `wizkill` alone asks for "a monster"
        force: match prompt_id {
            "getpos:call" => false,
            "question:answer" => world.asked_by_force(),
            _ => true,
        },
        travel: goal == Some(GetposGoal::Destination),
    }
}

impl GetposCursor {
    /// The cursor of the prompt `prompt_id`, `text`.
    pub fn open(session: &mut AgentSession, prompt_id: &str, text: &str) -> Self {
        let mut world = session.world().clone();
        let marked = world.getpos_marked();
        Self {
            ask: asked(session, prompt_id, text),
            at: session.cursor_start(prompt_id),
            valid: marked.is_some(),
            marked: marked.unwrap_or_default(),
            way: (world.plight.udx.into(), world.plight.udy.into()),
            browse: world.browsed().map(|_| true),
            ..Self::default()
        }
    }

    pub fn at(&self) -> Coord {
        self.at
    }

    /// Puts the cursor on `at`, as a mouse does.
    pub fn point(&mut self, at: Coord) {
        self.at = at;
    }

    /// The squares to mark and how; none when the question marks none or she hid them.
    pub fn marks(&self) -> (MarkStyle, &[Coord]) {
        match self.style {
            MarkStyle::Hidden => (MarkStyle::Hidden, &[]),
            style => (style, &self.marked),
        }
    }

    /// One key.
    // C: getpos.c getpos, the loop
    pub fn key(&mut self, session: &mut AgentSession, key: char) -> CursorStep {
        if self.describes(session) {
            self.said = false;
        }
        let fast = std::mem::take(&mut self.fast);
        if key == ESC && !fast {
            return self.ended(Answer::Cancel);
        }
        if let Some(&(_, pick)) = PICKS.iter().find(|(k, _)| *k == key) {
            return self.ended(match pick {
                PickKey::Traditional => Answer::Position(self.at),
                pick => Answer::Pick(self.at, pick),
            });
        }
        let (way, runs) = match command_for_key(key) {
            Some(Command::Run | Command::Rush) if !fast => {
                self.fast = true; // C reads the next key at once
                return self.step(None);
            }
            Some(Command::Move(dir)) => (dir.delta(), fast),
            Some(Command::ShiftMove(dir) | Command::RushMove(dir)) => (dir.delta(), true),
            _ => ((0, 0), false),
        };
        if way != (0, 0) {
            self.way = (way.0 as i32, way.1 as i32);
            self.at = match runs {
                true => session.world().getpos_fast(self.at, self.way),
                false => truncate_to_map(self.at, self.way),
            };
            return self.told(session);
        }
        self.special(session, key)
    }

    /// A key that is no way and picks nothing.
    // C: getpos.c getpos, the branches of gc.Cmd.spkeys
    fn special(&mut self, session: &mut AgentSession, key: char) -> CursorStep {
        match key {
            '?' | REDRAW => {
                if self.style == MarkStyle::Symbol {
                    self.style = MarkStyle::Background;
                }
                let help = || session.world().getpos_help(&self.ask, self.valid);
                let page = (key == '?').then(help);
                CursorStep {
                    page,
                    ..self.aims(session, Vec::new())
                }
            }
            '$' => {
                if self.valid {
                    self.style = self.style.next();
                }
                self.aims(session, Vec::new())
            }
            '#' => self.toggle_description(session),
            '"' | '!' | '*' => self.setting(session, key),
            '@' => {
                self.lists.iter_mut().flatten().for_each(|f| f.at = 0);
                self.at = session.world().hero_coord();
                self.told(session)
            }
            _ => match KEYS
                .iter()
                .position(|(k, _)| *k == key.to_ascii_lowercase())
            {
                Some(n) => self.step_to(session, n, key.is_ascii_uppercase()),
                None if QUITCHARS.contains(&key) => self.stray(session, Vec::new()),
                None => self.symbol(session, key),
            },
        }
    }

    // C: getpos.c getpos, NHKF_GETPOS_AUTODESC
    fn toggle_description(&mut self, session: &mut AgentSession) -> CursorStep {
        let on = !self.describes(session);
        match &mut self.browse {
            Some(browse) => *browse = on,
            None => switch(session, "autodescribe", on),
        }
        let world = session.world();
        let verbose = world.options.verbose;
        let line = GetposLine::Autodescribe { verbose, on }.text(world.locale);
        match on {
            true => self.says(session, vec![line]),
            false => self.aims(session, vec![line]),
        }
    }

    /// `"`, `!` and `*`: settings that last, the options of `O`.
    // C: getpos.c getpos, NHKF_GETPOS_LIMITVIEW, NHKF_GETPOS_MENU, NHKF_GETPOS_MOVESKIP
    fn setting(&mut self, session: &mut AgentSession, key: char) -> CursorStep {
        let options = &session.world().options;
        let (menu, moveskip) = (!options.getpos.menu, !options.getpos.moveskip);
        let line = match key {
            '!' => {
                switch(session, "whatis_menu", menu);
                GetposLine::Menu(menu)
            }
            '*' => {
                switch(session, "whatis_moveskip", moveskip);
                GetposLine::Moveskip(moveskip)
            }
            _ => {
                let (next, value) = match session.world().getloc_filter() {
                    Gfilter::None => (Gfilter::View, "view"),
                    Gfilter::View => (Gfilter::Area, "area"),
                    Gfilter::Area => (Gfilter::None, "none"),
                };
                session.set_quietly(&format!("whatis_filter:{value}"));
                self.lists = Default::default();
                GetposLine::Filter(next)
            }
        };
        let line = line.text(session.world().locale);
        self.says(session, vec![line])
    }

    /// The next thing of the kind `n` of [`KEYS`], the one before, or the menu of them all.
    // C: getpos.c getpos, NHKF_GETPOS_{MON,OBJ,DOOR,UNEX,INTERESTING,VALID}_{NEXT,PREV}
    fn step_to(&mut self, session: &mut AgentSession, n: usize, back: bool) -> CursorStep {
        let world = session.world();
        let gloc = KEYS[n].1;
        let within = match world.getloc_filter() {
            Gfilter::None => Within::All,
            Gfilter::View => Within::View,
            Gfilter::Area => Within::Area { towards: self.way },
        };
        if world.options.getpos.menu {
            // a copy is looked at: the hero learns nothing, and nothing is drawn
            return match (world.clone()).getpos_targets(gloc, within, self.ask.travel) {
                Err(line) => {
                    session.remember_lines(std::slice::from_ref(&line));
                    let mut step = self.told(session);
                    let told = step.top.get_or_insert_default();
                    told.insert(0, line);
                    step
                }
                Ok((title, rows)) => self.opens_menu(title, rows),
            };
        }
        let found = self.lists[n].get_or_insert_with(|| Found {
            squares: world.clone().gather_locs(gloc, within),
            at: 0,
        });
        // the hero's square is always the first, so there is one
        let count = found.squares.len().max(1);
        found.at = (found.at + if back { count - 1 } else { 1 }) % count;
        if let Some(&to) = found.squares.get(found.at) {
            self.at = to;
        }
        self.told(session)
    }

    // C: getpos.c getpos_menu
    fn opens_menu(&mut self, title: String, rows: Vec<(Coord, String)>) -> CursorStep {
        self.menu = rows.iter().map(|(at, _)| *at).collect();
        let rows = rows
            .into_iter()
            .map(|(at, text)| (Some(at), auto_line(text, None)));
        let ask = MenuAsk {
            id: "getpos",
            title,
            how: MenuMode::One,
        };
        let menu = match ask.ask(&mut rows.collect::<Vec<_>>()) {
            Reply::Ask(prompt) => Some(prompt),
            _ => None,
        };
        CursorStep {
            menu,
            ..self.step(None)
        }
    }

    /// The answer to the menu of [`CursorStep::menu`].
    // C: getpos.c getpos_menu, select_menu
    pub fn menu_picked(&mut self, session: &mut AgentSession, answer: &Answer) -> CursorStep {
        let row = match answer {
            Answer::Menu(rows) => rows.first().copied(),
            Answer::MenuCounts(rows) => rows.first().map(|r| r.0),
            _ => None,
        };
        let squares = std::mem::take(&mut self.menu);
        if let Some(&at) = row.and_then(|row| squares.get(row)) {
            self.at = at;
        }
        self.told(session)
    }

    /// The next square that shows the symbol `key`.
    // C: getpos.c getpos, `matching`
    fn symbol(&mut self, session: &mut AgentSession, key: char) -> CursorStep {
        let world = session.world();
        let locale = world.locale;
        match world.getpos_symbol(key, self.at) {
            Some(Some(at)) => {
                self.at = at;
                let cleared = std::mem::take(&mut self.said).then(Vec::new);
                let step = self.told(session);
                CursorStep {
                    top: step.top.or(cleared),
                    ..step
                }
            }
            Some(None) => {
                let line = GetposLine::NoSuchFeature(key).text(locale);
                self.says(session, vec![line])
            }
            None => {
                // C's keys are bytes; a letter beyond them is written as it is
                let name = u8::try_from(key).map_or_else(|_| key.to_string(), visctrl);
                let force = self.ask.force;
                let line = GetposLine::UnknownKey { key: &name, force }.text(locale);
                self.stray(session, vec![line])
            }
        }
    }

    /// After a key that means nothing the cursor stays, or it is over with "Done.".
    // C: getpos.c getpos, `force`
    fn stray(&mut self, session: &mut AgentSession, mut lines: Vec<String>) -> CursorStep {
        if self.ask.force {
            return match lines.is_empty() {
                true => self.told(session),
                false => self.says(session, lines),
            };
        }
        lines.push(GetposLine::Done.text(session.world().locale));
        session.said_first(lines);
        self.ended(Answer::Cancel)
    }

    fn step(&self, top: Option<Vec<String>>) -> CursorStep {
        CursorStep {
            at: self.at,
            top,
            page: None,
            menu: None,
            end: None,
        }
    }

    fn ended(&self, answer: Answer) -> CursorStep {
        CursorStep {
            end: Some(answer),
            ..self.step(None)
        }
    }

    /// `lines`, which stay until the next key.
    fn says(&mut self, session: &mut AgentSession, lines: Vec<String>) -> CursorStep {
        session.remember_lines(&lines);
        self.said = true;
        self.step(Some(lines))
    }

    /// `lines`, then the question again.
    // C: getpos.c getpos, show_goal_msg
    fn aims(&mut self, session: &mut AgentSession, mut lines: Vec<String>) -> CursorStep {
        let locale = session.world().locale;
        lines.push(Messages::move_cursor_to(&self.ask.goal, locale));
        self.says(session, lines)
    }

    /// The step, with the line of the square when it is described.
    // C: getpos.c getpos, auto_describe
    fn told(&mut self, session: &AgentSession) -> CursorStep {
        let describes = self.describes(session) && !self.said;
        let line = || self.description(session.world().clone());
        self.step(describes.then(|| vec![line()]))
    }

    fn describes(&self, session: &AgentSession) -> bool {
        self.browse
            .unwrap_or(session.world().options.getpos.autodescribe)
    }

    /// The line of the square under the cursor, read in a copy of the game: nothing is drawn
    /// and the hero learns nothing.
    // C: getpos.c auto_describe
    fn description(&self, mut copy: SimulationWorld) -> String {
        let at = self.at;
        let mut line = copy.first_match(at);
        let place = copy.coord_desc(at, copy.options.whatis_coord);
        if !place.is_empty() {
            line = format!("{line} {place}");
        }
        if copy.getpos_getvalid(at) == Some(false) {
            line += Messages::invalid_target(copy.locale);
        }
        if self.ask.travel && !copy.is_valid_travelpt(at, &mut Vec::new()) {
            line += Messages::no_travel_path(copy.locale);
        }
        line
    }
}

/// Sets a boolean option.
fn switch(session: &mut AgentSession, name: &str, on: bool) {
    let not = if on { "" } else { "!" };
    session.set_quietly(&format!("{not}{name}"));
}
