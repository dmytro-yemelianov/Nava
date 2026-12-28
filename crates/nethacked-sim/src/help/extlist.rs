//! `#?` (cmd.c `doextlist`): the menu of the extended commands, with its
//! toggle of those that complete themselves and its search.

use nethacked_arena::ItemId;
use nethacked_data::commands::{ExtCommand, EXT_COMMANDS};
use nethacked_i18n::words::Words;
use nethacked_i18n::{Locale, Messages};
use serde::{Deserialize, Serialize};

use crate::pager::checkfile::pmatch;
use crate::question::{AskForm, QuestionRow, Said, Then};
use crate::world::SimulationWorld;

/// C's `menumode` and `searchbuf`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtList {
    /// Only the commands that complete themselves.
    pub autocomplete_only: bool,
    /// The phrase searched for; empty for none.
    pub search: String,
}

/// The row that turns to the other set of commands, and its letter.
const TOGGLE: char = 'a';
/// The row that asks for a phrase; `s` is its second key.
const SEARCH: char = ':';
/// The row that goes back from a search; `:` is its second key.
const BACK: char = 's';

/// C's headings of the sections; the debug mode's commands are not run here.
pub const EXT_LIST_HEADING: &str = "Extended commands";

/// The commands of C's table that this game's command API has no use for.
// C: cmd.c extcmdlist
const NOT_LISTED: [&str; 6] = [
    "perminv",
    "redraw",
    "saveoptions",
    "shell",
    "suspend",
    "toggle",
];

// decided: C has the row `z` and a second section of the debug mode's commands: a tool of
// C's developers, which the command API does not run
fn listed(c: &&ExtCommand) -> bool {
    // typed: names of extended commands, cmd.c extcmdlist
    !c.wizard && !c.description.is_empty() && !NOT_LISTED.contains(&c.name)
}

impl SimulationWorld {
    /// `#?`: the list of the extended commands.
    // C: cmd.c doextlist
    pub fn doextlist(&mut self) {
        self.show_ext_list(ExtList::default());
    }

    // C: part of cmd.c doextlist
    fn show_ext_list(&mut self, list: ExtList) {
        let (words, loc) = (Words::HelpHeading, self.locale);
        let say = |en: &str| words.say(en, loc).to_string();
        let row = |letter, text| QuestionRow {
            item: ItemId::default(),
            letter,
            text,
        };
        let which = match list.autocomplete_only {
            true => "including",
            false => "excluding",
        };
        let toggle = format!("Switch to {which} commands that don't autocomplete");
        let search = match list.search.is_empty() {
            true => row(SEARCH, say("Search extended commands")),
            false => {
                let back = say("Switch back from search");
                row(BACK, format!("{back} (\"{}\")", list.search))
            }
        };
        let rows = vec![row(TOGGLE, say(&toggle)), search];
        let heads = self.ext_list_lines(&list, rows.len());
        let form = AskForm::Menu { rows, heads };
        self.ask(String::new(), form, Then::ExtList { list });
    }

    /// The lines around the two rows: the title before them, the commands after.
    // C: part of cmd.c doextlist
    fn ext_list_lines(&self, list: &ExtList, after: usize) -> Vec<(usize, String)> {
        let (words, loc) = (Words::HelpHeading, self.locale);
        let say = |en: &str| words.say(en, loc).to_string();
        let mut heads = vec![(0, say("Extended Commands List")), (0, String::new())];
        let mut add = |text: String| heads.push((after, text));
        add(String::new());
        let commands: Vec<_> = EXT_COMMANDS
            .iter()
            .filter(listed)
            .filter(|c| c.autocomplete || !list.autocomplete_only)
            .filter_map(|c| {
                let does = self.of_this_game(Messages::command_help(c.name, c.description, loc));
                found(&list.search, c.name, &does).then_some((c, does))
            })
            .collect();
        if !commands.is_empty() {
            add(say(EXT_LIST_HEADING));
            for (c, does) in &commands {
                add(format!(" {:<14} {:>4} {does}", c.name, flags_of(c)));
            }
            add(String::new());
        }
        if !list.search.is_empty() && commands.is_empty() {
            add(say("no matches"));
        } else {
            add(say("[A] Command autocompletes"));
            add(say("[m] Command accepts 'm' prefix"));
        }
        heads
    }

    /// A row picked from `#?`, or the phrase typed for its search.
    pub(crate) fn ext_list_answered(&mut self, list: ExtList, said: Said) {
        match said {
            Said::Line(text) => self.ext_search_typed(list, &text),
            said => self.ext_list_picked(list, said),
        }
    }

    /// The row picked from `#?`; no pick closes it.
    // C: part of cmd.c doextlist
    fn ext_list_picked(&mut self, mut list: ExtList, said: Said) {
        let Said::Picks(rows) = said else {
            return;
        };
        match rows.first() {
            Some(&(0, _)) => list.autocomplete_only = !list.autocomplete_only,
            Some(_) if !list.search.is_empty() => list.search.clear(),
            Some(_) => {
                let words = Words::HelpHeading;
                let prompt = words.say("Extended command list search phrase?", self.locale);
                let then = Then::ExtList { list };
                return self.ask(prompt.to_string(), AskForm::Line, then);
            }
            None => return,
        }
        self.show_ext_list(list);
    }

    /// The phrase typed; an empty one, or an escape, closes the list.
    // C: part of cmd.c doextlist
    fn ext_search_typed(&mut self, mut list: ExtList, text: &str) {
        // C: hacklib.c mungspaces
        list.search = text.split_whitespace().collect::<Vec<_>>().join(" ");
        if !list.search.is_empty() && !list.search.starts_with('\x1b') {
            self.show_ext_list(list);
        }
    }

    /// Only the debug mode tells of the extinct.
    // C: part of cmd.c doextlist
    fn of_this_game(&self, does: String) -> String {
        if self.wizard() || self.discover() {
            return does;
        }
        match self.locale {
            Locale::En => does.replace(" been genocided or become extinct", " been genocided"),
            Locale::Uk => does.replace("винищені та вимерлі", "винищені"),
        }
    }
}

/// C `strstri` and `pmatchi` of the phrase on the name or on what it does.
// C: part of cmd.c doextlist
fn found(search: &str, name: &str, does: &str) -> bool {
    let search = search.to_lowercase();
    let fits = |text: &str| {
        let text = text.to_lowercase();
        // typed: the phrase of the player, cmd.c doextlist
        text.contains(&search) || pmatch(&search, &text)
    };
    search.is_empty() || fits(name) || fits(does)
}

/// "", "[m]", "[A]" or "[mA]".
// C: cmd.c doc_extcmd_flagstr
fn flags_of(c: &ExtCommand) -> String {
    let m = if c.m_prefix { "m" } else { "" };
    let a = if c.autocomplete { "A" } else { "" };
    match c.m_prefix || c.autocomplete {
        true => format!("[{m}{a}]"),
        false => String::new(),
    }
}
