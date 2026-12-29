//! `O`'s menus of the frontends' settings that have a few values, and what C says of a pick.

use nethacked_data::option_defaults as d;
use nethacked_i18n::words::Words;

use super::choices::mark;
use super::{Menu, Said};
use crate::events::GameEvent;
use crate::options::{VI_BRANCH, VI_NAME, VI_NUMBER};
use crate::world::{say, SimulationWorld};

/// The rows of `versinfo`'s menu: each one's letter, bit and text.
// C: options.c handler_versinfo
const VERSIONS: [(char, u8, &str); 3] = [
    ('n', VI_NUMBER, "version number"),
    ('g', VI_NAME, "game name"),
    ('b', VI_BRANCH, "(not applicable)"),
];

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
        for (letter, _, text) in VERSIONS {
            menu.row(Some(letter), self.value_word(text).into(), String::new());
        }
    }

    /// The second key of row `row` of `versinfo`'s menu, if that is the menu that is up: its bit.
    // C: options.c handler_versinfo (n + '0')
    pub fn version_key(&self, row: usize) -> Option<char> {
        self.ticked_rows()?;
        VERSIONS.get(row).map(|row| char::from(b'0' + row.1))
    }

    /// The rows of `versinfo`'s menu that are ticked when it opens.
    pub(super) fn version_ticks(&self) -> Vec<usize> {
        let bits = self.options.screen.versinfo;
        let rows = VERSIONS.iter().enumerate();
        let on = rows.filter(|(_, row)| bits & row.1 != 0);
        on.map(|(at, _)| at).collect()
    }

    /// What was ticked when `versinfo`'s menu was left. An escape, or no tick, keeps the value;
    /// the one line comes in each case.
    // C: options.c handler_versinfo, optfn_versinfo (do_handler)
    pub(super) fn versions_ticked(&mut self, said: &Said, events: &mut Vec<GameEvent>) {
        let before = self.options.screen.versinfo;
        if let Said::Picks(picks) = said {
            let ticked = picks.iter().filter_map(|&(row, _)| VERSIONS.get(row));
            let bits = ticked.fold(0, |bits, row| bits | row.1);
            if bits != 0 {
                self.set_said(&format!("versinfo:{bits}"), events);
            }
        }
        let now = self.options.screen.versinfo;
        let template = match now == before {
            true => "'versinfo' not changed, still %s.",
            false => "'versinfo' changed to %s.",
        };
        let line = Words::Setter.fill(template, &[&now.to_string()], self.locale);
        say(events, &line);
    }

    /// Sets what a menu picked, and says what C's `handler_` of the option says of it.
    // C: options.c handler_perminv_mode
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
            _ => return,
        };
        say(events, &line);
    }
}
