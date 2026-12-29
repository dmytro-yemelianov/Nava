//! The lists of patterns C's file has besides the autopickup exceptions: the colours of the
//! menus' lines (`MENUCOLOR`) and what is done with a message (`MSGTYPE`). Each pattern is a
//! regular expression, found anywhere in the line; the newest is asked first.

use super::compound::atoi;
use super::set::SetOutcome;
use super::{NewGameOptions, Options};
use crate::events::GameEvent;
use crate::naming::mungspaces;
use crate::wish::fuzzymatch;
use crate::world::{say, SimulationWorld};
use nethacked_data::option_defaults as d;
use nethacked_types::Locale;
use regex_lite::Regex;
use serde::{Deserialize, Serialize};

pub use nethacked_data::NO_COLOR;

/// C `struct menucoloring`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MenuColor {
    pub pattern: String,
    /// C's colour, 0 (black) to 15 (white); [`NO_COLOR`] leaves the line's own.
    pub color: u8,
    /// C's `ATR_*`: 0 none, 1 bold, 2 dim, 3 italic, 4 underline, 5 blink, 7 inverse.
    pub attr: u8,
}

impl MenuColor {
    /// What follows the pattern: `=color` and `&attribute`, the colour's name with `space` for
    /// its spaces.
    // C: options.c handler_menu_colors, all_options_menucolors
    pub(crate) fn suffix(&self, space: &str) -> String {
        let color = name_of(d::COLOR_NAMES, self.color).replace(' ', space);
        match self.attr {
            0 => format!("={color}"),
            attr => format!("={color}&{}", name_of(d::ATTR_NAMES, attr)),
        }
    }

    /// The statement that gives it again.
    // C: options.c all_options_menucolors
    pub fn statement(&self) -> String {
        format!("MENUCOLOR=\"{}\"{}", self.pattern, self.suffix(" "))
    }
}

/// What is done with a message, C's `MSGTYP_*`.
// C: include/hack.h
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MessageShow {
    /// It is shown.
    Show,
    /// It is not shown again right after itself.
    Norep,
    /// It is not shown.
    Hide,
    /// It is shown, and `--More--` comes after it.
    Stop,
}

/// C `msgtype_names[]`: the name, what it does, and its line in the menu; empty for another
/// name of one above.
// C: options.c
pub(crate) const MESSAGE_SHOWS: [(&str, MessageShow, &str); 6] = [
    ("show", MessageShow::Show, "Show message normally"),
    ("hide", MessageShow::Hide, "Hide message"),
    ("noshow", MessageShow::Hide, ""),
    (
        "stop",
        MessageShow::Stop,
        "Prompt for more after the message",
    ),
    ("more", MessageShow::Stop, ""),
    ("norep", MessageShow::Norep, "Do not repeat the message"),
];

/// C `struct plinemsg_type`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessageType {
    pub pattern: String,
    pub show: MessageShow,
}

impl MessageType {
    // C: options.c msgtype2name
    pub(crate) fn name(&self) -> &'static str {
        let row = MESSAGE_SHOWS.iter().find(|row| row.1 == self.show);
        row.map_or("show", |row| row.0)
    }

    /// The statement that gives it again.
    // C: options.c all_options_msgtypes
    pub fn statement(&self) -> String {
        format!("MSGTYPE={} \"{}\"", self.name(), self.pattern)
    }
}

fn matches(pattern: &str, line: &str) -> bool {
    Regex::new(pattern).is_ok_and(|r| r.is_match(line))
}

// C: coloratt.c clr2colorname, attr2attrname
fn name_of(names: &[(&'static str, u8, bool)], value: u8) -> &'static str {
    names.iter().find(|n| n.1 == value).map_or("none", |n| n.0)
}

/// The value of a name, `-`, `_`, spaces and letter case aside.
// C: coloratt.c match_str2clr, match_str2attr
fn value_of(names: &[(&str, u8, bool)], text: &str) -> Option<u8> {
    let same = |n: &&(&str, u8, bool)| fuzzymatch(text.as_bytes(), n.0.as_bytes(), b" -_");
    names.iter().find(same).map(|n| n.1)
}

impl Options {
    /// The colour and the attribute of a menu's line, with `menucolors` on.
    // C: windows.c get_menu_coloring
    pub fn menu_coloring(&self, line: &str) -> Option<(u8, u8)> {
        let colors = self.screen.menu_colors.iter();
        let mut colors = colors.filter(|_| self.screen.menucolors);
        let found = colors.find(|c| matches(&c.pattern, line))?;
        Some((found.color, found.attr))
    }

    /// What is done with the message `line`; `norep` is a line C says by `Norep`.
    // C: options.c msgtype_type
    pub fn message_show(&self, line: &str, norep: bool) -> MessageShow {
        let mut types = self.screen.message_types.iter();
        match types.find(|t| matches(&t.pattern, line)) {
            Some(found) => found.show,
            None if norep => MessageShow::Norep,
            None => MessageShow::Show,
        }
    }

    /// Whether `pattern` is an expression; if not, the complaint under C's `heading`.
    // decided: C gives the words of its system's regex library: this game gives its library's
    // C: options.c test_regex_pattern
    pub(crate) fn test_pattern(pattern: &str, heading: &str, out: &mut SetOutcome) -> bool {
        match Regex::new(pattern) {
            Ok(_) => true,
            Err(error) => {
                out.complain(heading, &[&error.to_string()]);
                false
            }
        }
    }

    /// A new colour, in front of the others, which turns `menucolors` on.
    // C: coloratt.c add_menu_coloring_parsed
    pub(crate) fn add_menu_color(&mut self, color: MenuColor, out: &mut SetOutcome) {
        out.accepted = Self::test_pattern(&color.pattern, "Menucolor regex error: %s", out);
        if out.accepted {
            self.screen.menu_colors.insert(0, color);
            self.screen.menucolors = true;
        }
    }

    // C: options.c msgtype_add
    pub(crate) fn add_message_type(&mut self, one: MessageType, out: &mut SetOutcome) {
        out.accepted = Self::test_pattern(&one.pattern, "MSGTYPE regex error: %s", out);
        if out.accepted {
            self.screen.message_types.insert(0, one);
        }
    }

    // C: coloratt.c add_menu_coloring
    fn read_menu_color(&mut self, mapping: &str, locale: Locale) -> SetOutcome {
        let mut out = SetOutcome::new(false, locale);
        let Some((pattern, style)) = mapping.split_once('=') else {
            out.complain("Malformed MENUCOLOR", &[]);
            return out;
        };
        let style = mungspaces(style);
        let (color, attr) = match style.split_once('&') {
            Some((color, attr)) => (color, Some(attr)),
            None => (style.as_str(), None),
        };
        let number = || {
            let digits = color.starts_with(|c: char| c.is_ascii_digit());
            digits.then(|| atoi(color)).filter(|n| *n < 16)
        };
        let named = value_of(d::COLOR_NAMES, color);
        let Some(value) = named.or_else(|| number().map(|n| n as u8)) else {
            let cut: String = color.chars().take(60).collect();
            out.complain("Unknown color '%s'", &[&cut]);
            return out;
        };
        let attr = match attr.map(|a| (a, value_of(d::ATTR_NAMES, a))) {
            None => 0,
            Some((_, Some(attr))) => attr,
            Some((typed, None)) => {
                let cut: String = typed.chars().take(50).collect();
                out.complain("Unknown text attribute '%s'", &[&cut]);
                return out;
            }
        };
        let color = MenuColor {
            pattern: unquoted(pattern).into(),
            color: value,
            attr,
        };
        self.add_menu_color(color, &mut out);
        out
    }

    // C: options.c msgtype_parse_add
    fn read_message_type(&mut self, mapping: &str, locale: Locale) -> SetOutcome {
        let mut out = SetOutcome::new(false, locale);
        let Some((name, pattern)) = scan_message(mapping) else {
            out.complain("Malformed MSGTYPE", &[]);
            return out;
        };
        let starts = |full: &str| {
            let start = full.get(..name.len());
            start.is_some_and(|s| s.eq_ignore_ascii_case(name))
        };
        match MESSAGE_SHOWS.iter().find(|row| starts(row.0)) {
            None => out.complain("Unknown message type '%s'", &[name]),
            Some(row) => {
                let pattern = pattern.to_string();
                let one = MessageType {
                    pattern,
                    show: row.1,
                };
                self.add_message_type(one, &mut out);
            }
        }
        out
    }
}

/// The pattern without the quotes around it, if both are there.
// C: coloratt.c add_menu_coloring
fn unquoted(pattern: &str) -> &str {
    let inside = |quote: char| {
        let rest = pattern.strip_prefix(quote)?;
        rest.trim_end().strip_suffix(quote)
    };
    inside('"').or_else(|| inside('\'')).unwrap_or(pattern)
}

/// C `sscanf(str, "%10s \"%255[^\"]\"", msgtype, pattern) == 2`.
fn scan_message(text: &str) -> Option<(&str, &str)> {
    let text = text.trim_start();
    let word = text.find(char::is_whitespace).unwrap_or(text.len());
    let end = text.char_indices().nth(10).map_or(word, |c| c.0.min(word));
    let rest = text[end..].trim_start().strip_prefix('"')?;
    let quote = rest.find('"').unwrap_or(rest.len());
    let cut = rest[..quote].char_indices().nth(255).map_or(quote, |c| c.0);
    (cut > 0).then(|| (&text[..end], &rest[..cut]))
}

impl NewGameOptions {
    /// Adds the colour of a `MENUCOLOR` statement: `"pattern"=color&attribute`.
    // C: cfgfiles.c cnf_line_MENUCOLOR
    pub fn add_menu_color_in(&mut self, mapping: &str, locale: Locale) -> SetOutcome {
        self.options.read_menu_color(mapping, locale)
    }

    /// Adds the type of a `MSGTYPE` statement: `hide "pattern"`.
    // C: cfgfiles.c cnf_line_MSGTYPE
    pub fn add_message_type_in(&mut self, mapping: &str, locale: Locale) -> SetOutcome {
        self.options.read_message_type(mapping, locale)
    }
}

impl SimulationWorld {
    /// Adds a colour of the menus' lines: `"pattern"=color&attribute`.
    pub fn add_menu_color(&mut self, mapping: &str) -> SetOutcome {
        self.options.read_menu_color(mapping, self.locale)
    }

    /// Adds a message's type: `hide "pattern"`, `stop`, `norep` or `show`.
    pub fn add_message_type(&mut self, mapping: &str) -> SetOutcome {
        self.options.read_message_type(mapping, self.locale)
    }

    /// The version as the status shows it (`showvers`), after a space if `indent`.
    // C: version.c status_version
    pub fn status_version(&self, indent: bool) -> String {
        super::screen::version_text(self.options.screen.versinfo, indent)
    }
}

impl SimulationWorld {
    /// [`say`] of a line that no `MSGTYPE` hides.
    // C: pline.c urgent_pline
    pub(crate) fn say_urgent(&self, events: &mut Vec<GameEvent>, text: &str) {
        let from = events.len();
        say(events, text);
        self.urgent_from(from, events);
    }

    /// Makes the lines of `events` from the `from`-th on urgent.
    // C: pline.c urgent_pline
    pub fn urgent_from(&self, from: usize, events: &mut Vec<GameEvent>) {
        mark_from(from, GameEvent::Urgent, events);
    }

    /// No `MSGTYPE` hides the lines of `events` from the `from`-th on; an Escape drops them.
    // C: invent.c hide_unhide_msgtypes
    pub(crate) fn unhide_from(&self, from: usize, events: &mut Vec<GameEvent>) {
        if !self.options.screen.message_types.is_empty() {
            mark_from(from, GameEvent::Unhidden, events);
        }
    }
}

/// Puts `mark` before each line of `events` from the `from`-th on.
fn mark_from(from: usize, mark: GameEvent, events: &mut Vec<GameEvent>) {
    for event in events.split_off(from) {
        if matches!(event, GameEvent::LogMessage { .. }) {
            events.push(mark.clone());
        }
        events.push(event);
    }
}
