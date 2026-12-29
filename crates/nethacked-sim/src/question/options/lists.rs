//! `O`'s menus of the lists of patterns: the autopickup exceptions, the colours of the menus'
//! lines and the types of the messages. Each adds a new one, lists them and removes some.

use nethacked_data::option_defaults as d;
use nethacked_i18n::words::Words;

use super::choices::mark;
use super::{AskForm, Entry, Menu, Said, State, Then};
use crate::events::GameEvent;
use crate::naming::mungspaces;
use crate::options::{MenuColor, MessageType, Options, SetOutcome, MESSAGE_SHOWS, NO_COLOR};
use crate::world::{say, SimulationWorld};

/// One list: C's names of the option and of its menus.
// C: options.c handle_add_list_remove, handler_autopickup_exception, handler_menu_colors,
// handler_msgtype; include/optlist.h NHOPTO
struct List {
    option: &'static str,
    section: &'static str,
    description: &'static str,
    add: &'static str,
    list: &'static str,
    remove: &'static str,
    prompt: &'static str,
    listed: &'static str,
    removed: &'static str,
}

const EXCEPTIONS: List = List {
    option: "autopickup exceptions",
    section: "Behavior",
    description: "edit autopickup exceptions",
    add: "add new autopickup exception",
    list: "list autopickup exceptions",
    remove: "remove existing autopickup exception",
    prompt: "What new autopickup exception pattern?",
    listed: "List of autopickup exceptions",
    removed: "Remove which autopickup exceptions",
};

const COLORS: List = List {
    option: "menu colors",
    section: "Status",
    description: "change colors used in menus",
    add: "add new menucolor",
    list: "list menucolors",
    remove: "remove existing menucolor",
    prompt: "What new menucolor pattern?",
    listed: "List of menu colors",
    removed: "Remove which menu colors",
};

const MESSAGES: List = List {
    option: "message types",
    section: "Advanced",
    description: "edit message types",
    add: "add new message type",
    list: "list message types",
    remove: "remove existing message type",
    prompt: "What new message pattern?",
    listed: "List of message types",
    removed: "Remove which message types",
};

const LISTS: [List; 3] = [EXCEPTIONS, COLORS, MESSAGES];

/// The menus inside a list's own, which one left without a pick goes back to.
const LIST: &str = "list";
const REMOVE: &str = "remove";
/// The menus that ask what a new pattern does.
const COLOR: &str = "color";
const ATTR: &str = "attr";
const SHOW: &str = "show";

/// The list a menu's name is of, and the menu inside it, empty for its first one.
fn read(sub: &str) -> Option<(&'static List, &str)> {
    let (option, menu) = sub.split_once('/').unwrap_or((sub, ""));
    let list = LISTS.iter().find(|l| l.option == option)?;
    Some((list, menu))
}

/// Whether `option` is one of the lists.
pub(super) fn is_list(option: &str) -> bool {
    LISTS.iter().any(|l| l.option == option)
}

fn inside(list: &List, menu: &str) -> Option<String> {
    Some(format!("{}/{menu}", list.option))
}

impl SimulationWorld {
    /// The lines of a list, the newest first.
    // C: options.c handler_autopickup_exception, handler_menu_colors, handler_msgtype
    fn list_lines(&self, list: &List) -> Vec<String> {
        let o = &self.options;
        // typed: C's names of the lists, include/optlist.h
        match list.option {
            "menu colors" => {
                let color = |c: &MenuColor| format!("\"{}\"{}", c.pattern, c.suffix("-"));
                o.screen.menu_colors.iter().map(color).collect()
            }
            "message types" => {
                let one = |m: &MessageType| format!("{:<5} \"{}\"", m.name(), m.pattern);
                o.screen.message_types.iter().map(one).collect()
            }
            _ => {
                let exceptions = o.autopickup_exceptions.iter();
                let sign = |grab| if grab { '<' } else { '>' };
                let text = exceptions.map(|a| format!("\"{}{}\"", sign(a.grab), a.pattern));
                text.collect()
            }
        }
    }

    // C: options.c optfn_o_autopickup_exceptions, optfn_o_menu_colors, optfn_o_message_types
    pub(super) fn list_entries(&self) -> Vec<Entry> {
        let entry = |list: &'static List| {
            let count = self.list_lines(list).len().to_string();
            Entry {
                name: list.option,
                section: list.section,
                description: list.description,
                value: Words::HelpHeading.fill("(%s currently set)", &[&count], self.locale),
                boolean: false,
                action: format!("l:{}:", list.option),
            }
        };
        LISTS.iter().map(entry).collect()
    }

    /// The rows of one of the menus, and its title; `None` if `sub` is none of them.
    pub(super) fn list_menu(&self, menu: &mut Menu, sub: &str) -> Option<String> {
        let (list, inner) = read(sub)?;
        let words = |en| Words::HelpHeading.say(en, self.locale).to_string();
        let action = |to: &str| format!("l:{}:{to}", list.option);
        let lines = self.list_lines(list);
        Some(match inner {
            COLOR | ATTR | SHOW => self.style_rows(menu, inner, &action("")),
            LIST | REMOVE => {
                // typed: C's name of the list, include/optlist.h
                if list.option == "autopickup exceptions" && !lines.is_empty() {
                    menu.head(words("Always pickup '<'; never pickup '>'"));
                }
                for text in lines {
                    match inner {
                        LIST => menu.head(text),
                        _ => menu.row(None, text, action("gone")),
                    }
                }
                words(if inner == LIST {
                    list.listed
                } else {
                    list.removed
                })
            }
            _ => {
                menu.row(Some('a'), words(list.add), action("add"));
                if !lines.is_empty() {
                    menu.row(Some('l'), words(list.list), action(LIST));
                    menu.row(Some('r'), words(list.remove), action(REMOVE));
                }
                menu.row(Some('x'), words("exit this menu"), action("exit"));
                words("Do what?")
            }
        })
    }

    /// The rows that say what a new pattern does.
    // C: coloratt.c query_color, query_attr; options.c query_msgtype
    fn style_rows(&self, menu: &mut Menu, inner: &str, action: &str) -> String {
        let heading = |en| Words::HelpHeading.say(en, self.locale).to_string();
        let value = |en| Words::OptionValue.say(en, self.locale);
        let (names, default, title) = match inner {
            COLOR => (d::COLOR_NAMES, NO_COLOR, "Pick a color"),
            ATTR => (d::ATTR_NAMES, 0, "Pick an attribute"),
            _ => {
                let rows = MESSAGE_SHOWS.iter().filter(|row| !row.2.is_empty());
                for (name, _, help) in rows {
                    menu.row(None, value(help).into(), format!("{action}={name}"));
                }
                return heading("How to show the message");
            }
        };
        for (name, at, _) in names.iter().filter(|n| !n.2) {
            let text = format!("{} {}", mark(*at == default), value(name));
            menu.row(None, text, format!("{action}={at}"));
        }
        heading(title)
    }

    /// The pick of a row of these menus, or what was ticked in the menu to remove.
    // C: options.c handle_add_list_remove
    pub(super) fn list_picked(
        &mut self,
        mut state: State,
        (option, row): (&str, &str),
        said: &Said,
        events: &mut Vec<GameEvent>,
    ) {
        let Some((list, _)) = read(option) else {
            return;
        };
        state.sub = match row {
            "add" => {
                let prompt = Words::HelpHeading.say(list.prompt, self.locale).to_string();
                let name = format!("{option}\n{}", state.write());
                return self.ask(prompt, AskForm::Line, Then::OptionValue { name });
            }
            "exit" => None,
            "gone" => {
                self.remove_listed(list, said);
                Some(option.into())
            }
            "" => Some(option.into()),
            LIST | REMOVE => inside(list, row),
            style => self.style_picked(&mut state, list, style.trim_start_matches('='), events),
        };
        self.show_options(state);
    }

    /// The colour, attribute or type picked for the new pattern; the next menu.
    // C: options.c handler_menu_colors, handler_msgtype
    fn style_picked(
        &mut self,
        state: &mut State,
        list: &List,
        picked: &str,
        events: &mut Vec<GameEvent>,
    ) -> Option<String> {
        let mut out = SetOutcome::new(false, self.locale);
        let menu = state.sub.as_deref().and_then(read).map(|m| m.1);
        match menu {
            Some(COLOR) => {
                state.color = picked.parse().unwrap_or(NO_COLOR);
                return inside(list, ATTR);
            }
            Some(ATTR) => {
                let color = MenuColor {
                    pattern: std::mem::take(&mut state.pattern),
                    color: state.color,
                    attr: picked.parse().unwrap_or(0),
                };
                self.options.add_menu_color(color, &mut out);
            }
            _ => {
                let pattern = std::mem::take(&mut state.pattern);
                // typed: C's names of the types, options.c msgtype_names
                if let Some(row) = MESSAGE_SHOWS.iter().find(|row| row.0 == picked) {
                    let show = row.1;
                    let one = MessageType { pattern, show };
                    self.options.add_message_type(one, &mut out);
                }
            }
        }
        out.messages.iter().for_each(|line| say(events, line));
        Some(list.option.into())
    }

    /// Where a menu left without a pick goes on; `None` leaves these menus. Nothing picked is
    /// the colour or attribute that was marked.
    // C: options.c handler_autopickup_exception; coloratt.c query_color, query_attr
    pub(super) fn list_left(
        &mut self,
        state: &mut State,
        said: &Said,
        events: &mut Vec<GameEvent>,
    ) -> Option<String> {
        let sub = state.sub.clone()?;
        let (list, inner) = read(&sub)?;
        let empty = matches!(said, Said::Picks(_));
        match inner {
            COLOR if empty => self.style_picked(state, list, &NO_COLOR.to_string(), events),
            ATTR if empty => self.style_picked(state, list, "0", events),
            COLOR | ATTR | SHOW => Some(list.option.into()),
            LIST | REMOVE if empty => Some(list.option.into()),
            _ => None,
        }
    }

    // C: options.c remove_autopickup_exception, free_one_msgtype; coloratt.c
    // free_one_menu_coloring
    fn remove_listed(&mut self, list: &List, said: &Said) {
        let Said::Picks(picks) = said else {
            return;
        };
        let mut row = 0;
        let mut stays = || {
            row += 1;
            !picks.iter().any(|&(picked, _)| picked == row - 1)
        };
        let o = &mut self.options;
        // typed: C's names of the lists, include/optlist.h
        match list.option {
            "menu colors" => o.screen.menu_colors.retain(|_| stays()),
            "message types" => o.screen.message_types.retain(|_| stays()),
            _ => o.autopickup_exceptions.retain(|_| stays()),
        }
    }

    /// The pattern typed for a new one. Escape leaves these menus.
    // C: options.c handler_autopickup_exception, handler_menu_colors, handler_msgtype
    pub(super) fn pattern_typed(
        &mut self,
        option: &str,
        mut state: State,
        said: Said,
        events: &mut Vec<GameEvent>,
    ) {
        state.sub = None;
        if let (Said::Line(line), Some((list, _))) = (said, read(option)) {
            state.sub = Some(option.into());
            let mut out = SetOutcome::new(false, self.locale);
            // typed: C's names of the lists, include/optlist.h
            let (heading, menu) = match option {
                "menu colors" => ("MENUCOLORS regex: %s", COLOR),
                "message types" => ("MSGTYPE regex: %s", SHOW),
                _ => {
                    let pattern = mungspaces(&line);
                    if !pattern.is_empty() {
                        out = self.add_exception(&format!("\"{pattern}\""));
                    }
                    ("", "")
                }
            };
            if !menu.is_empty()
                && !line.is_empty()
                && Options::test_pattern(&line, heading, &mut out)
            {
                state.pattern = line;
                state.sub = inside(list, menu);
            }
            out.messages.iter().for_each(|line| say(events, line));
        }
        self.show_options(state);
    }
}
