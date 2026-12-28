//! `O`'s menus of the autopickup exceptions: a new one, their list and the ones to remove.

use nethacked_i18n::words::Words;

use super::{AskForm, Entry, Menu, Said, State, Then};
use crate::events::GameEvent;
use crate::naming::mungspaces;
use crate::world::{say, SimulationWorld};

/// C's name of the option, and of its first menu.
// C: include/optlist.h
pub(super) const EXCEPTIONS: &str = "autopickup exceptions";
const LIST: &str = "autopickup exceptions/list";
const REMOVE: &str = "autopickup exceptions/remove";

impl SimulationWorld {
    // C: options.c optfn_o_autopickup_exceptions
    pub(super) fn exceptions_entry(&self) -> Entry {
        let count = self.options.autopickup_exceptions.len().to_string();
        Entry {
            name: EXCEPTIONS,
            section: "Behavior",
            description: "edit autopickup exceptions",
            value: Words::HelpHeading.fill("(%s currently set)", &[&count], self.locale),
            boolean: false,
            action: "e:".into(),
        }
    }

    /// The rows of one of the menus, and its title; `None` if `name` is none of them.
    // C: options.c handler_autopickup_exception, handle_add_list_remove
    pub(super) fn exceptions_menu(&self, menu: &mut Menu, sub: &str) -> Option<String> {
        let words = |en| Words::HelpHeading.say(en, self.locale).to_string();
        let exceptions = &self.options.autopickup_exceptions;
        if sub == EXCEPTIONS {
            menu.row(
                Some('a'),
                words("add new autopickup exception"),
                "e:add".into(),
            );
            if !exceptions.is_empty() {
                let list = words("list autopickup exceptions");
                menu.row(Some('l'), list, format!("e:{LIST}"));
                let remove = words("remove existing autopickup exception");
                menu.row(Some('r'), remove, format!("e:{REMOVE}"));
            }
            menu.row(Some('x'), words("exit this menu"), "e:exit".into());
            return Some(words("Do what?"));
        }
        if !exceptions.is_empty() && (sub == LIST || sub == REMOVE) {
            menu.head(words("Always pickup '<'; never pickup '>'"));
        }
        for ape in exceptions {
            let text = format!("\"{}{}\"", if ape.grab { '<' } else { '>' }, ape.pattern);
            match sub {
                LIST => menu.head(text),
                REMOVE => menu.row(None, text, "e:gone".into()),
                _ => return None,
            }
        }
        match sub {
            LIST => Some(words("List of autopickup exceptions")),
            REMOVE => Some(words("Remove which autopickup exceptions")),
            _ => None,
        }
    }

    /// The pick of a row of these menus, or what was ticked in the menu to remove.
    // C: options.c handler_autopickup_exception
    pub(super) fn exceptions_picked(&mut self, mut state: State, row: &str, said: &Said) {
        state.sub = match row {
            "add" => {
                let prompt = "What new autopickup exception pattern?";
                let prompt = Words::HelpHeading.say(prompt, self.locale).to_string();
                let name = format!("{EXCEPTIONS}\n{}", state.write());
                return self.ask(prompt, AskForm::Line, Then::OptionValue { name });
            }
            "exit" => None,
            "gone" => {
                self.remove_exceptions(said);
                Some(EXCEPTIONS.into())
            }
            "" => Some(EXCEPTIONS.into()),
            menu => Some(menu.into()),
        };
        self.show_options(state);
    }

    /// Where a menu left without a pick goes on: the list and the empty choice go back to the
    /// first of these menus.
    // C: options.c handler_autopickup_exception
    pub(super) fn exceptions_left(&self, state: &State, said: &Said) -> Option<String> {
        let inner = matches!(state.sub.as_deref(), Some(LIST | REMOVE));
        (inner && matches!(said, Said::Picks(_))).then(|| EXCEPTIONS.into())
    }

    // C: options.c remove_autopickup_exception
    fn remove_exceptions(&mut self, said: &Said) {
        let Said::Picks(picks) = said else {
            return;
        };
        let mut row = 0;
        self.options.autopickup_exceptions.retain(|_| {
            row += 1;
            !picks.iter().any(|&(picked, _)| picked == row - 1)
        });
    }

    /// The pattern typed for a new exception. Escape leaves these menus.
    // C: options.c handler_autopickup_exception
    pub(super) fn exception_typed(
        &mut self,
        mut state: State,
        said: Said,
        events: &mut Vec<GameEvent>,
    ) {
        state.sub = None;
        if let Said::Line(line) = said {
            let pattern = mungspaces(&line);
            if !pattern.is_empty() {
                for line in self.add_exception(&format!("\"{pattern}\"")).messages {
                    say(events, &line);
                }
            }
            state.sub = Some(EXCEPTIONS.into());
        }
        self.show_options(state);
    }
}
