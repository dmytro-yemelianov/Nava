//! `O`: the menu of the options in C's sections, one pick at a time until a menu is left.
//! A boolean changes at once, an option with a few values opens a menu of them, any other
//! asks for its new value.
//!
//! The options that only draw C's screen are the frontends': the menu shows those it is
//! given ([`SimulationWorld::ask_options`]) and keeps their values in the question itself,
//! where the frontend reads them ([`SimulationWorld::drawn_options`]).

mod choices;
mod lists;
mod screen;
mod state;

use nethacked_arena::ItemId;
use nethacked_data::option_defaults::OPTION_INFO;
use nethacked_i18n::words::Words;
use nethacked_types::Locale;

use super::{AskForm, PendingQuestion, QuestionRow, Said, Then};
use crate::events::GameEvent;
use crate::world::{say, SimulationWorld};
use state::State;

/// The letter of a menu's row, as C numbers them: `a`-`z`, then `A`-`Z`.
pub(crate) fn row_letter(row: usize) -> char {
    let letters = ('a'..='z').chain('A'..='Z');
    letters.cycle().nth(row).unwrap_or('a')
}

/// C `OptS_type`, without the last.
const SECTIONS: [&str; 4] = ["General", "Behavior", "Map", "Status"];

/// The section of the options that C's `#optionsfull` alone shows.
const ADVANCED: &str = "Advanced";

// decided: C's `runmode` says how often a run is drawn: a run here ends in one step, and no
// frontend animates it
// decided: C's `msghistory` sizes tty's recall and is set only before the game
// (`set_gameview`): each frontend keeps its own log
// decided: C's `use_inverse` shows a detected monster in inverse: the screen of this game
// marks a pet or a pile so, and no detected monster
// decided: C's `symset` and `roguesymset` pick a set of symbols from the file `symbols`, the
// second for the Rogue level: each frontend draws the map with its own symbols, and no set is read
/// The options a frontend draws, each with its section and C's description.
// C: include/optlist.h
const DRAWN: [(&str, &str, &str); 4] = [
    ("hilite_pet", "Map", "use highlight for pets"),
    (
        "sparkle",
        "Map",
        "display sparkly effect when resisting magic",
    ),
    ("showexp", "Status", "show experience points in status line"),
    ("time", "Status", "display game turns in status line"),
];

/// One option's row: its name, section, description and value, and what its pick does.
struct Entry {
    name: &'static str,
    section: &'static str,
    description: &'static str,
    value: String,
    boolean: bool,
    action: String,
}

/// The rows of a menu being built, and what each does.
#[derive(Default)]
struct Menu {
    rows: Vec<QuestionRow>,
    heads: Vec<(usize, String)>,
    actions: Vec<String>,
    lettered: usize,
}

impl Menu {
    fn head(&mut self, text: String) {
        self.heads.push((self.rows.len(), text));
    }

    /// A row under the next letter, or under `letter`.
    fn row(&mut self, letter: Option<char>, text: String, action: String) {
        let letter = letter.unwrap_or_else(|| {
            self.lettered += 1;
            row_letter(self.lettered - 1)
        });
        self.rows.push(QuestionRow {
            item: ItemId::default(),
            letter,
            text,
        });
        self.actions.push(action);
    }
}

/// The value as the menu shows it: the words of a list each in the game's language.
fn value_words(value: &str, locale: Locale) -> String {
    let word = |w: &str| Words::OptionValue.say(w, locale).to_string();
    if Words::OptionValue.uk(value).is_some() {
        return word(value);
    }
    let joined = |sep: &str| value.split(sep).map(word).collect::<Vec<_>>().join(sep);
    match value.contains(" + ") {
        true => joined(" + "),
        false => joined(" "),
    }
}

impl SimulationWorld {
    /// The menu of the options, with none of a frontend's.
    // C: options.c doset_simple
    pub(crate) fn ask_option(&mut self) {
        self.ask_options(&[], false);
    }

    /// The menu of the options with the values of those a frontend draws, `drawn`;
    /// `advanced` opens it at the options of `#optionsfull`, C's `m O`.
    // C: options.c doset_simple, doset
    pub fn ask_options(&mut self, drawn: &[(String, bool)], advanced: bool) {
        self.show_options(State {
            advanced,
            drawn: drawn.to_vec(),
            ..State::default()
        });
    }

    /// The values of the frontend's options while the menu of options is up.
    pub fn drawn_options(&self) -> Option<Vec<(String, bool)>> {
        let Some(PendingQuestion::Ask(q)) = &self.pending else {
            return None;
        };
        match &q.then {
            Then::Options { names } => names.last().map(|last| State::read(last).drawn),
            Then::OptionValue { name } => name.split_once('\n').map(|(_, s)| State::read(s).drawn),
            _ => None,
        }
    }

    /// The rows ticked when the menu that is up was opened; `None` if it takes no ticks.
    pub(super) fn ticked_rows(&self) -> Option<Vec<usize>> {
        let Some(PendingQuestion::Ask(q)) = &self.pending else {
            return None;
        };
        let Then::Options { names } = &q.then else {
            return None;
        };
        // typed: an option's name, options.c:489 parseoptions
        let versions = State::read(names.last()?).sub.as_deref() == Some("versinfo");
        versions.then(|| self.version_ticks())
    }

    fn show_options(&mut self, state: State) {
        let loc = self.locale;
        let mut menu = Menu::default();
        let title = match &state.sub {
            Some(name) => self.choice_menu(&mut menu, name),
            None => {
                self.main_menu(&mut menu, &state);
                Words::HelpHeading.say("Options", loc).to_string()
            }
        };
        let form = AskForm::Menu {
            rows: menu.rows,
            heads: menu.heads,
        };
        let mut names = menu.actions;
        names.push(state.write());
        self.ask(title, form, Then::Options { names });
    }

    fn option_entry(&self, name: &'static str) -> Option<Entry> {
        let info = OPTION_INFO.iter().find(|o| o.name == name)?;
        Some(Entry {
            name,
            section: info.section,
            description: info.description,
            value: self.option_value(name)?,
            boolean: !info.compound,
            action: format!("o:{name}"),
        })
    }

    /// The options of the menu, by name within their sections.
    fn entries(&self, state: &State) -> Vec<Entry> {
        let in_play = OPTION_INFO.iter().filter(|o| !o.start_only);
        let mut entries: Vec<Entry> = in_play.filter_map(|o| self.option_entry(o.name)).collect();
        for &(name, section, description) in &DRAWN {
            let Some((_, on)) = state.drawn.iter().find(|(n, _)| n == name) else {
                continue;
            };
            entries.push(Entry {
                name,
                section,
                description,
                value: on.to_string(),
                boolean: true,
                action: format!("d:{name}"),
            });
        }
        entries.extend(self.list_entries());
        entries.sort_by_key(|e| e.name.to_ascii_lowercase());
        entries
    }

    // C: options.c doset_simple_menu
    fn main_menu(&self, menu: &mut Menu, state: &State) {
        let loc = self.locale;
        let help = if state.help { "hide help" } else { "show help" };
        let help = Words::HelpHeading.say(help, loc).to_string();
        menu.row(Some('?'), help, "?help".into());
        let entries = self.entries(state);
        let width = entries
            .iter()
            .map(|e| Words::OptionName.say(e.name, loc).chars().count())
            .max()
            .unwrap_or(0);
        let sections: &[&str] = match state.advanced {
            true => &[ADVANCED],
            false => &SECTIONS,
        };
        for section in sections {
            let mut inside = entries.iter().filter(|e| e.section == *section).peekable();
            if inside.peek().is_some() {
                menu.head(Words::OptionValue.say(section, loc).to_string());
            }
            for entry in inside {
                self.entry_row(menu, entry, width, state.help);
            }
        }
        if !state.advanced {
            let more = format!("{}...", Words::OptionValue.say(ADVANCED, loc));
            menu.row(None, more, "?more".into());
        }
    }

    fn entry_row(&self, menu: &mut Menu, e: &Entry, width: usize, help: bool) {
        let loc = self.locale;
        let value = match (e.boolean, e.value.as_str()) {
            (true, "true") => "X".to_string(),
            (true, _) => " ".to_string(),
            (false, "") => String::new(),
            (false, v) => value_words(v, loc),
        };
        let name = Words::OptionName.say(e.name, loc);
        let mut text = format!("{name:<width$} [{value}]");
        let for_pickup = [
            "pickup_types",
            "pickup_thrown",
            "pickup_stolen",
            "dropped_nopick",
        ];
        // typed: the options C marks "(for autopickup)", options.c doset_simple_menu
        if for_pickup.contains(&e.name) {
            let note = Words::HelpHeading.say("(for autopickup)", loc);
            text = format!("{text}  {note}");
        }
        menu.row(None, text, e.action.clone());
        if help && !e.description.is_empty() {
            let line = Words::OptionDescription.say(e.description, loc);
            menu.head(format!("    {line}"));
        }
    }

    /// The pick, or the leaving, of a menu of options: the next menu, if any.
    // C: options.c doset_simple, doset_simple_menu
    pub(super) fn option_picked(
        &mut self,
        names: &[String],
        said: Said,
        events: &mut Vec<GameEvent>,
    ) {
        let Some(mut state) = names.last().map(|last| State::read(last)) else {
            return;
        };
        // typed: an option's name, options.c:489 parseoptions
        if state.sub.as_deref() == Some("versinfo") {
            state.sub = None;
            self.versions_ticked(&said, events);
            return self.show_options(state);
        }
        let row = match &said {
            Said::Picks(picks) => picks.first().map(|&(row, _)| row),
            _ => None,
        };
        let action = row.and_then(|row| names[..names.len() - 1].get(row));
        let Some(action) = action else {
            if let Some(menu) = self.list_left(&mut state, &said, events) {
                state.sub = Some(menu);
                return self.show_options(state);
            }
            // a menu of values goes back to the options; `#optionsfull` to `O` when `O` showed
            // it, and closes after `m O` or its name
            // C: options.c doset_simple
            let in_values = state.sub.take().is_some();
            if in_values
                || (std::mem::take(&mut state.advanced) && std::mem::take(&mut state.from_simple))
            {
                self.show_options(state);
            }
            return;
        };
        let mut parts = action.splitn(3, ':');
        let (kind, name) = (parts.next(), parts.next().unwrap_or_default());
        let statement = parts.next().unwrap_or_default();
        match kind {
            Some("?help") => state.help = !state.help,
            Some("?more") => (state.advanced, state.from_simple) = (true, true),
            Some("d") => state.flip(name),
            Some("l") => {
                return self.list_picked(state, (name, statement), &said, events);
            }
            Some("o") => return self.open_option(state, name, events),
            Some("s") => {
                state.sub = None;
                self.handler_set(name, statement, events);
            }
            Some("t") => self.handler_set(name, statement, events),
            _ => {}
        }
        self.show_options(state);
    }

    // C: options.c doset_simple_menu
    fn open_option(&mut self, mut state: State, name: &str, events: &mut Vec<GameEvent>) {
        let Some(info) = OPTION_INFO.iter().find(|o| o.name == name) else {
            return;
        };
        if !info.compound {
            // typed: what `option_value` says of a boolean
            let on = self.option_value(name).is_some_and(|v| v == "true");
            let bang = if on { "!" } else { "" };
            self.set_said(&format!("{bang}{name}"), events);
        } else if choices::has_menu(name) {
            state.sub = Some(name.to_string());
        } else {
            let loc = self.locale;
            let shown = Words::OptionName.say(name, loc);
            let prompt = Words::HelpHeading.fill("Set %s to what?", &[shown], loc);
            let name = format!("{name}\n{}", state.write());
            return self.ask(prompt, AskForm::Line, Then::OptionValue { name });
        }
        self.show_options(state);
    }

    /// The value typed for a compound option; Escape leaves it. The menu comes back.
    // C: options.c doset_simple_menu
    pub(super) fn option_typed(&mut self, name: &str, said: Said, events: &mut Vec<GameEvent>) {
        let (name, state) = name.split_once('\n').unwrap_or((name, ""));
        if lists::is_list(name) {
            return self.pattern_typed(name, State::read(state), said, events);
        }
        if let Said::Line(value) = said {
            self.set_said(&format!("{name}:{value}"), events);
        }
        self.show_options(State::read(state));
    }

    fn set_said(&mut self, text: &str, events: &mut Vec<GameEvent>) {
        // C: `give_opt_msg` is off in the menu
        for line in self.change_option(text, false).messages {
            say(events, &line);
        }
    }
}
