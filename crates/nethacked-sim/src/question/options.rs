//! `O`: the choice of an option and of its value. A boolean changes at once; any
//! other asks for its new value.

use nethacked_arena::ItemId;
use nethacked_data::option_defaults::OPTION_INFO;

use super::{AskForm, QuestionRow, Said, Then};
use crate::events::GameEvent;
use crate::world::{say, SimulationWorld};

/// The letter of a menu's row, as C numbers them: `a`-`z`, then `A`-`Z`.
pub(crate) fn row_letter(row: usize) -> char {
    let letters = ('a'..='z').chain('A'..='Z');
    letters.cycle().nth(row).unwrap_or('a')
}

impl SimulationWorld {
    /// The menu of the options that can change in play, each with its value.
    // not modelled: the sections, the help lines and the menus of C's compound
    // options, which each frontend draws (F1)
    // C: options.c doset_simple_menu
    pub(crate) fn ask_option(&mut self) {
        let mut names = Vec::new();
        let mut rows = Vec::new();
        for info in OPTION_INFO.iter().filter(|o| !o.start_only) {
            let Some(value) = self.option_value(info.name) else {
                continue;
            };
            rows.push(QuestionRow {
                item: ItemId::default(),
                letter: row_letter(rows.len()),
                text: format!("{} [{value}]", info.name),
            });
            names.push(info.name.to_string());
        }
        let heads = Vec::new();
        let form = AskForm::Menu { rows, heads };
        self.ask("Options".to_string(), form, Then::Options { names });
    }

    /// The option picked from the menu.
    // C: options.c doset_simple_menu
    pub(super) fn option_picked(
        &mut self,
        names: &[String],
        said: Said,
        events: &mut Vec<GameEvent>,
    ) {
        let Said::Picks(picks) = said else {
            return;
        };
        let Some(name) = picks.first().and_then(|&(row, _)| names.get(row)) else {
            return;
        };
        let info = OPTION_INFO.iter().find(|o| o.name == name);
        if info.is_some_and(|o| o.compound) {
            let prompt = format!("Set {name} to what?");
            let then = Then::OptionValue { name: name.clone() };
            return self.ask(prompt, AskForm::Line, then);
        }
        // typed: what `option_value` says of a boolean
        let on = self.option_value(name).is_some_and(|v| v == "true");
        let bang = if on { "!" } else { "" };
        self.set_said(&format!("{bang}{name}"), events);
    }

    /// The value typed for a compound option; Escape leaves it.
    // C: options.c doset_simple_menu
    pub(super) fn option_typed(&mut self, name: &str, said: Said, events: &mut Vec<GameEvent>) {
        if let Said::Line(value) = said {
            self.set_said(&format!("{name}:{value}"), events);
        }
    }

    fn set_said(&mut self, text: &str, events: &mut Vec<GameEvent>) {
        for line in self.set_option(text).messages {
            say(events, &line);
        }
    }
}
