//! `?` and what its menu shows (pager.c `dohelp`): the version, the texts of the game, the
//! options and the extended commands. A frontend lists its own keys.

use nethacked_arena::ItemId;
use nethacked_data::commands::EXT_COMMANDS;
use nethacked_data::option_defaults::OPTION_INFO;
use nethacked_i18n::words::Words;
use nethacked_i18n::{Locale, Messages};

use crate::events::GameEvent;
use crate::question::{AskForm, QuestionRow, Said, Then};
use crate::world::{say, SimulationWorld};

/// What a row of the help shows.
#[derive(Clone, Copy)]
enum HelpItem {
    Version,
    /// A text of the game by its name, C's name of the file.
    File(HelpFile),
    Symbol,
    Key,
    Options,
    ExtendedCommands,
}

/// The files of the help.
#[derive(Clone, Copy)]
enum HelpFile {
    Help,
    Commands,
    History,
    Options,
    OptionMenu,
    License,
}

impl HelpFile {
    /// C's name: `HELP`, `SHELP`, `HISTORY`, `OPTIONFILE`, `OPTMENUHELP`, `LICENSE`.
    // C: include/global.h, config.h
    fn name(self) -> &'static str {
        match self {
            Self::Help => "help",
            Self::Commands => "hh",
            Self::History => "history",
            Self::Options => "opthelp",
            Self::OptionMenu => "optmenu",
            Self::License => "license",
        }
    }
}

/// What a run of the program tells once: C's static variables, which no save keeps.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ToldOnce {
    /// The tip of `&`.
    // C: `once` of pager.c dowhatdoes
    pub whatdoes: bool,
    /// The version of Lua, for `m V`.
    // C: nhlua.c get_lua_version
    pub lua_version: bool,
}

/// The rows of C's `help_menu_items` that this game keeps. Left out, for the frontends know
/// them or there are none: the full list of keys, the menu's control keys, the command line,
/// the support address, the debug commands.
const HELP_ROWS: [(HelpItem, &str); 11] = [
    (HelpItem::Version, "About NetHack (version information)."),
    (
        HelpItem::File(HelpFile::Help),
        "Long description of the game and commands.",
    ),
    (HelpItem::File(HelpFile::Commands), "List of game commands."),
    (
        HelpItem::File(HelpFile::History),
        "Concise history of NetHack.",
    ),
    (HelpItem::Symbol, "Info on a character in the game display."),
    (HelpItem::Key, "Info on what a given key does."),
    (HelpItem::Options, "List of game options."),
    (
        HelpItem::File(HelpFile::Options),
        "Longer explanation of game options.",
    ),
    (
        HelpItem::File(HelpFile::OptionMenu),
        "Using the %s command to set options.",
    ),
    (HelpItem::ExtendedCommands, "List of extended commands."),
    (HelpItem::File(HelpFile::License), "The NetHack license."),
];

/// C's name of the command that sets options, which has no key of its own.
// C: pager.c setopt_cmd
const SETOPT_CMD: &str = "'#optionsfull' or 'm O'";

/// The commands of C's table that this game does not have: of its debug mode, its options
/// and its window, and what only a program in a terminal has a use for.
// C: cmd.c extcmdlist
const MISSING: [&str; 16] = [
    "debugfuzzer",
    "levelchange",
    "lightsources",
    "migratemons",
    "panic",
    "perminv",
    "polyself",
    "redraw",
    "saveoptions",
    "shell",
    "stats",
    "suspend",
    "timeout",
    "toggle",
    "vision",
    "wmode",
];

/// Whether this game does not have the command `name` of C's table.
// C: cmd.c extcmdlist, WIZMODECMD
pub(crate) fn is_missing(name: &str) -> bool {
    name.starts_with("wiz") || MISSING.contains(&name)
}

/// The commands that the list leaves out, though a frontend has them or tells of their keys.
const NOT_LISTED: [&str; 6] = ["#", "?", "exploremode", "optionsfull", "prevmsg", "version"];

fn page(events: &mut Vec<GameEvent>, title: &str, lines: Vec<String>) {
    let title = title.to_string();
    events.push(GameEvent::Page { title, lines });
}

fn show_file(file: HelpFile, events: &mut Vec<GameEvent>) {
    let name = file.name().to_string();
    events.push(GameEvent::ShowFile { name });
}

/// `names` with commas between and a full stop at the end, in lines of 79 columns at most.
// C: options.c next_opt
fn list_of_names<'a>(names: impl Iterator<Item = &'a str>) -> Vec<String> {
    let mut lines = vec![String::new()];
    for name in names {
        let line = lines.last().map_or(0, String::len);
        if line + name.len() + 2 > 79 {
            lines.push(String::new());
        }
        if let Some(line) = lines.last_mut() {
            line.push_str(name);
            line.push_str(", ");
        }
    }
    if let Some(last) = lines.last_mut() {
        last.truncate(last.trim_end_matches(", ").len());
        last.push('.');
    }
    lines.iter().map(|l| l.trim_end().to_string()).collect()
}

impl SimulationWorld {
    /// `?`: its menu.
    // C: pager.c dohelp
    pub(crate) fn dohelp(&mut self) {
        let (words, loc) = (Words::HelpHeading, self.locale);
        let row = |((_, text), letter): (&(HelpItem, &str), char)| QuestionRow {
            item: ItemId::default(),
            letter,
            text: words.fill(text, &[SETOPT_CMD], loc),
        };
        let form = AskForm::Menu {
            rows: HELP_ROWS.iter().zip('a'..).map(row).collect(),
            heads: Vec::new(),
        };
        let prompt = words.say("Select one item:", loc).to_string();
        self.ask(prompt, form, Then::HelpMenu);
    }

    /// The row picked from `?`'s menu.
    // C: part of pager.c dohelp
    pub(crate) fn help_picked(&mut self, said: Said, events: &mut Vec<GameEvent>) {
        let Said::Picks(rows) = said else {
            return;
        };
        let Some(&(item, _)) = rows.first().and_then(|&(row, _)| HELP_ROWS.get(row)) else {
            return;
        };
        match item {
            HelpItem::Version => self.doextversion(events),
            HelpItem::File(file) => show_file(file, events),
            HelpItem::Symbol => self.dowhatis(events),
            HelpItem::Key => self.dowhatdoes(events),
            HelpItem::Options => self.option_help(events),
            HelpItem::ExtendedCommands => self.doextlist(events),
        }
    }

    /// `#history`.
    // C: pager.c dohistory
    pub(crate) fn dohistory(&mut self, events: &mut Vec<GameEvent>) {
        show_file(HelpFile::History, events);
    }

    /// `V`: this game's version in a line, or all of it after `m`.
    // C: version.c doversion, getversionstring
    pub(crate) fn doversion(&mut self, menu_requested: bool, events: &mut Vec<GameEvent>) {
        if menu_requested {
            return self.doextversion(events);
        }
        say(events, &version());
    }

    /// The version and what it was made after. C goes on with how its program was compiled.
    // C: version.c doextversion
    fn doextversion(&mut self, events: &mut Vec<GameEvent>) {
        // C: nhlua.c get_lua_version, whose state draws as every one does; it is asked for once
        if !std::mem::replace(&mut self.moveloop.told_once.lua_version, true) {
            if let Ok(lua) = self.nhl_init() {
                self.nhl_done(lua);
            }
        }
        let after = Messages::made_after_nethack(self.locale);
        page(events, "", vec![version(), String::new(), after.into()]);
    }

    /// The names of the options, and what those with a value are for.
    // not modelled: the names of the configuration file and of the environment's variable,
    // which are the command line's, and the options of C's screen (F1)
    // C: options.c option_help
    fn option_help(&mut self, events: &mut Vec<GameEvent>) {
        let (words, loc) = (Words::HelpHeading, self.locale);
        let say = |en: &str| words.say(en, loc).to_string();
        let mut lines = vec![
            String::new(),
            say("Boolean options (which can be negated by prefixing them with '!' or \"no\"):"),
        ];
        let switches = OPTION_INFO.iter().filter(|o| !o.compound);
        lines.extend(list_of_names(switches.map(|o| o.name)));
        lines.extend([String::new(), say("Compound options:")]);
        let compound: Vec<_> = OPTION_INFO.iter().filter(|o| o.compound).collect();
        for (i, option) in compound.iter().enumerate() {
            let name = format!("`{}'", option.name);
            let what = Words::OptionDescription.say(option.description, loc);
            let end = if i + 1 < compound.len() { ',' } else { '.' };
            lines.push(format!("{name:<20} - {what}{end}"));
        }
        lines.extend([
            String::new(),
            say("Some of the options can only be set before the game is started;"),
            say("those items will not be selectable in the 'O' command's menu."),
        ]);
        page(events, &say("NetHack Options Help:"), lines);
    }

    /// The commands of `#` with what they do.
    // not modelled: C's search and its marks of the commands that complete themselves or take
    // `m`; a frontend searches its page (F1)
    // C: cmd.c doextlist
    fn doextlist(&mut self, events: &mut Vec<GameEvent>) {
        let (words, loc) = (Words::HelpHeading, self.locale);
        let mut lines = vec![words.say("Extended commands", loc).to_string()];
        let listed = EXT_COMMANDS.iter().filter(|c| {
            let hidden = is_missing(c.name) || NOT_LISTED.contains(&c.name);
            !hidden && !c.description.is_empty()
        });
        lines.extend(listed.map(|c| {
            let does = Messages::command_help(c.name, c.description, loc);
            format!(" {:<14} {}", c.name, self.of_this_game(does))
        }));
        page(events, words.say("Extended Commands List", loc), lines);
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

/// This game's name and version.
// C: version.c getversionstring
fn version() -> String {
    format!("NetHackED {}", env!("CARGO_PKG_VERSION"))
}
