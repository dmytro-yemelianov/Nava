//! `O`'s menus of the frontends' settings that have a few values, and what C says of a pick.

use nethacked_data::option_defaults as d;
use nethacked_i18n::words::Words;

use super::choices::mark;
use super::Menu;
use crate::events::GameEvent;
use crate::options::{VI_BRANCH, VI_NAME, VI_NUMBER};
use crate::world::{say, SimulationWorld};

impl SimulationWorld {
    fn value_word(&self, en: &'static str) -> &'static str {
        Words::OptionValue.say(en, self.locale)
    }

    /// The rows of one of these menus, and its title; `None` if `name` has none here.
    pub(super) fn screen_menu(&self, menu: &mut Menu, name: &str) -> Option<String> {
        // typed: an option's name, options.c:489 parseoptions
        let title = match name {
            "menu_objsyms" => {
                self.objsym_rows(menu);
                "Set object symbols in menus to what?"
            }
            "number_pad" => {
                self.number_pad_rows(menu);
                "Select number_pad mode:"
            }
            "perminv_mode" => {
                self.pack_mode_rows(menu);
                "Choose permanent inventory mode:"
            }
            "versinfo" => {
                self.version_rows(menu);
                "Select version information flags:"
            }
            _ => return None,
        };
        Some(Words::HelpHeading.say(title, self.locale).to_string())
    }

    // C: options.c handler_menu_objsyms
    fn objsym_rows(&self, menu: &mut Menu) {
        for (i, (name, help)) in d::OBJSYM_MODES.iter().enumerate() {
            let on = usize::from(self.options.screen.menu_objsyms) == i;
            let name = self.value_word(name);
            let text = format!("{name:<12.12} {}", self.value_word(help));
            self.pick_row(menu, "menu_objsyms", &i.to_string(), on, &text);
        }
    }

    // C: options.c handler_number_pad
    fn number_pad_rows(&self, menu: &mut Menu) {
        let rows = [
            (0, " 0 (off)"),
            (1, " 1 (on)"),
            (2, " 2 (on, MSDOS compatible)"),
            (3, " 3 (on, phone-style digit layout)"),
            (4, " 4 (on, phone-style layout, MSDOS compatible)"),
            (-1, "-1 (off, 'z' to move upper-left, 'y' to zap wands)"),
        ];
        for (mode, text) in rows {
            let on = self.options.screen.number_pad == mode;
            let text = format!("{} {}", mark(on), self.value_word(text));
            menu.row(None, text, format!("s:number_pad:number_pad:{mode}"));
        }
    }

    // C: options.c handler_perminv_mode
    fn pack_mode_rows(&self, menu: &mut Menu) {
        let modes = d::PERMINV_MODES.iter().enumerate();
        for (i, (name, _, help)) in modes.filter(|(_, row)| !row.0.is_empty()) {
            let on = usize::from(self.options.screen.perminv_mode) == i;
            let shown = self.value_word(name);
            let text = format!("{shown:<8}{}", self.value_word(help));
            self.pick_row(menu, "perminv_mode", name, on, &text);
        }
    }

    // C: options.c handler_versinfo
    fn version_rows(&self, menu: &mut Menu) {
        let bits = self.options.screen.versinfo;
        let rows = [
            ('n', VI_NUMBER, "version number"),
            ('g', VI_NAME, "game name"),
            ('b', VI_BRANCH, "(not applicable)"),
        ];
        for (letter, bit, text) in rows {
            // C keeps the value when nothing is ticked
            let next = if bits == bit { bits } else { bits ^ bit };
            let text = format!("{} {}", mark(bits & bit != 0), self.value_word(text));
            menu.row(Some(letter), text, format!("t:versinfo:versinfo:{next}"));
        }
    }

    /// Sets what a menu picked, and says what C's `handler_` of the option says of it.
    // C: options.c handler_perminv_mode, optfn_versinfo (do_handler)
    pub(super) fn handler_set(&mut self, name: &str, text: &str, events: &mut Vec<GameEvent>) {
        let before = self.options.screen.clone();
        self.set_said(text, events);
        let screen = &self.options.screen;
        // typed: an option's name, options.c:489 parseoptions
        let line = match name {
            "perminv_mode" => {
                let template = match screen.perminv_mode == before.perminv_mode {
                    true => "'perminv_mode' is still '%s' (%s).",
                    false => "'perminv_mode' changed to '%s' (%s).",
                };
                let mode = d::PERMINV_MODES[usize::from(screen.perminv_mode)];
                Words::Setter.fill(template, &[mode.0, self.value_word(mode.2)], self.locale)
            }
            "versinfo" => {
                let template = match screen.versinfo == before.versinfo {
                    true => "'versinfo' not changed, still %s.",
                    false => "'versinfo' changed to %s.",
                };
                let bits = screen.versinfo.to_string();
                Words::Setter.fill(template, &[&bits], self.locale)
            }
            _ => return,
        };
        say(events, &line);
    }
}
