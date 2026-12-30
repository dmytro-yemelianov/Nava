//! The options a frontend keeps for the next game: statements of C's config file, one a
//! line. The engine's setter reads them; the few that only draw the screen are read here.

use nethacked_sim::options::{
    option_of, AutopickupException, NewGameOptions, PlayMode, SetOutcome,
};
use nethacked_sim::{Coord, SimulationWorld};
use nethacked_types::Locale;

use crate::screen::Screen;
use crate::session::AgentSession;

/// The options the frontends draw, each with its value when nothing is set.
pub const DRAWN: [(&str, bool); 4] = [
    ("hilite_pet", true),
    ("showexp", false),
    ("sparkle", true),
    ("time", true),
];

/// The name and value a statement of a drawn option means.
fn drawn_statement(line: &str) -> Option<(&'static str, bool)> {
    let (name, on) = match line.strip_prefix('!') {
        Some(name) => (name, false),
        None => (line, true),
    };
    DRAWN
        .iter()
        .find(|(n, _)| *n == name)
        .map(|&(n, _)| (n, on))
}

/// The statement of `name`'s value, if it is not the value it has when nothing is set.
fn drawn_line(name: &str, on: bool) -> Option<String> {
    let changed = DRAWN.iter().any(|&(n, d)| n == name && d != on);
    let not = if on { "" } else { "!" };
    changed.then(|| format!("{not}{name}"))
}

/// The statements that add a pattern to a list, each in front of those before it.
// typed: the statements of a config file
// C: cfgfiles.c cnf_line_AUTOPICKUP_EXCEPTION, cnf_line_MENUCOLOR, cnf_line_MSGTYPE
const LISTS: [&str; 3] = ["autopickup_exception", "MENUCOLOR", "MSGTYPE"];

/// The list a statement adds to, as a place in [`LISTS`], and what it adds.
fn pattern_of(line: &str) -> Option<(usize, &str)> {
    let mapping = |name: &str| {
        let rest = line.strip_prefix(name)?;
        rest.trim_start().strip_prefix([':', '='])
    };
    let mut lists = LISTS.iter().enumerate();
    lists.find_map(|(i, name)| Some((i, mapping(name)?.trim())))
}

/// The option a kept line sets; a pattern's line adds to its list instead.
fn set_by(line: &str) -> Option<&'static str> {
    // the setter would read MENUCOLOR as a short form of `menucolors`
    option_of(line).filter(|_| pattern_of(line).is_none())
}

/// The statements that give the game's lists again.
// C: options.c all_options_apes, all_options_menucolors, all_options_msgtypes
fn pattern_lines(world: &SimulationWorld) -> [Vec<String>; 3] {
    let o = &world.options;
    let exception = |ape: &AutopickupException| {
        let grab = if ape.grab { '<' } else { '>' };
        format!("autopickup_exception=\"{grab}{}\"", ape.pattern)
    };
    let colors = o.screen.menu_colors.iter().rev();
    let types = o.screen.message_types.iter().rev();
    [
        o.autopickup_exceptions
            .iter()
            .rev()
            .map(exception)
            .collect(),
        colors.map(|c| c.statement()).collect(),
        types.map(|t| t.statement()).collect(),
    ]
}

/// The kept statements, and the values the game had when they were last compared.
#[derive(Debug, Default, Clone)]
pub struct KeptOptions {
    lines: Vec<String>,
    seen: Vec<(&'static str, Option<String>)>,
    seen_lists: [Vec<String>; 3],
}

impl KeptOptions {
    pub fn parse(text: &str) -> Self {
        let lines = text.lines().map(str::trim);
        let lines = lines.filter(|l| !l.is_empty() && !l.starts_with('#'));
        Self {
            lines: lines.map(String::from).collect(),
            ..Self::default()
        }
    }

    /// Keeps `statement` as it stands, in place of the earlier ones of its option when
    /// they add nothing to it.
    pub fn push(&mut self, statement: &str) {
        let statement = statement.trim().to_string();
        let same = |line: &String| match (set_by(&statement), drawn_statement(&statement)) {
            (Some(name), _) => set_by(line) == Some(name),
            (None, Some((name, _))) => drawn_statement(line).is_some_and(|(n, _)| n == name),
            (None, None) => false,
        };
        let others = self.lines.iter().filter(|l| !same(l)).cloned();
        let mut alone = Self {
            lines: others.collect(),
            ..Self::default()
        };
        alone.lines.push(statement.clone());
        self.lines.push(statement);
        // some values add to what was set: then the earlier lines stay
        let options = |k: &Self| (k.new_game(Locale::En).0, k.drawn());
        if options(&alone) == options(self) {
            self.lines = alone.lines;
        }
    }

    pub fn text(&self) -> String {
        self.lines.iter().map(|l| format!("{l}\n")).collect()
    }

    /// The options of a new game, and what the setter says of the lines it refuses.
    // C: cfgfiles.c read_config_file
    pub fn new_game(&self, locale: Locale) -> (NewGameOptions, Vec<String>) {
        let mut start = NewGameOptions::default();
        let mut said = Vec::new();
        for line in &self.lines {
            said.extend(Self::read_line(&mut start, line, locale).messages);
        }
        (start, said)
    }

    /// Sets one kept line in `start`; a drawn option's is read by [`Self::drawn`].
    pub(crate) fn read_line(start: &mut NewGameOptions, line: &str, locale: Locale) -> SetOutcome {
        if drawn_statement(line).is_some() {
            return SetOutcome::done();
        }
        match pattern_of(line) {
            Some((0, mapping)) => start.add_exception_in(mapping, locale),
            Some((1, mapping)) => start.add_menu_color_in(mapping, locale),
            Some((_, mapping)) => start.add_message_type_in(mapping, locale),
            None => start.set_statement_in(line, locale),
        }
    }

    /// These lines and then `more`, which may set what C takes only at the start: the
    /// options of a new game and the lines to keep. `Err` is the setter's complaint of a
    /// statement of `more` it refuses.
    pub fn and(
        &self,
        more: &[String],
        locale: Locale,
    ) -> Result<(NewGameOptions, KeptOptions), String> {
        let mut named = self.clone();
        let (mut start, _) = named.new_game(locale);
        let mut refused = Vec::new();
        for statement in more {
            let outcome = Self::read_line(&mut start, statement.trim(), locale);
            if !outcome.accepted {
                refused.extend(outcome.messages);
            }
            named.push(statement);
        }
        match refused.is_empty() {
            true => Ok((start, named)),
            false => Err(refused.join(" ")),
        }
    }

    /// The game of these lines, `start`, for a player who may not play in the debug mode: it
    /// begins in the explore mode instead. Whether it asked for the debug mode, however that
    /// was spelled.
    // C: options.c set_playmode, where authorize_wizard_mode says no
    pub fn without_debug(&mut self, start: &mut NewGameOptions) -> bool {
        let asked = start.options.playmode == PlayMode::Debug;
        if asked {
            start.options.playmode = PlayMode::Explore;
            self.push("playmode:explore");
        }
        asked
    }

    /// The values of the drawn options.
    pub fn drawn(&self) -> Vec<(String, bool)> {
        let value = |name: &str, default: bool| {
            let kept = self.lines.iter().filter_map(|l| drawn_statement(l));
            kept.filter(|(n, _)| *n == name)
                .next_back()
                .map_or(default, |k| k.1)
        };
        DRAWN
            .iter()
            .map(|&(name, default)| (name.to_string(), value(name, default)))
            .collect()
    }

    /// Takes the game's values as they are: only what changes from them is kept.
    pub fn watch(&mut self, session: &AgentSession) {
        let world = session.world();
        self.seen = world.option_statements();
        self.seen_lists = pattern_lines(world);
    }

    /// Keeps what changed since [`Self::watch`] or the last call, and the drawn values;
    /// true if the text differs.
    pub fn note(&mut self, session: &AgentSession, drawn: &[(String, bool)]) -> bool {
        let world = session.world();
        let before = sorted(&self.lines);
        let lists = pattern_lines(world);
        let colored = lists[1] != self.seen_lists[1];
        for (i, lines) in lists.iter().enumerate() {
            if *lines != self.seen_lists[i] {
                self.lines
                    .retain(|l| pattern_of(l).is_none_or(|(at, _)| at != i));
                self.lines.extend(lines.iter().cloned());
            }
        }
        self.seen_lists = lists;
        let now = world.option_statements();
        for (name, statement) in &now {
            // a colour turns `menucolors` on: the statement of that option comes after them
            // typed: the option's name, include/optlist.h
            let again = colored && *name == "menucolors";
            let same = |(n, s): &(&str, Option<String>)| n == name && s == statement;
            if !again && self.seen.iter().any(same) {
                continue;
            }
            self.lines.retain(|l| set_by(l) != Some(*name));
            self.lines.extend(statement.clone());
        }
        self.seen = now;
        let kept = self.drawn();
        for (name, on) in drawn {
            if kept.iter().any(|(n, k)| n == name && k == on) {
                continue;
            }
            self.lines
                .retain(|l| drawn_statement(l).is_none_or(|(n, _)| n != name));
            self.lines.extend(drawn_line(name, *on));
        }
        before != sorted(&self.lines)
    }
}

fn sorted(lines: &[String]) -> Vec<String> {
    let mut lines = lines.to_vec();
    lines.sort();
    lines
}

impl AgentSession {
    /// The screen as a frontend draws it: `pet` marks what it highlights, a
    /// pet with `hilite_pet` and a pile with `hilite_pile`.
    // C: wintty.c tty_print_glyph (MG_PET, MG_OBJPILE)
    pub fn drawn_screen(&self) -> Screen {
        let (world, pets) = (self.world(), self.draws("hilite_pet"));
        let mut screen = self.screen();
        for (y, row) in screen.rows.iter_mut().enumerate() {
            for (x, cell) in row.iter_mut().enumerate() {
                let at = Coord::new_unchecked(x, y);
                let pile = world.options.shows.hilite_pile && world.shows_pile(at, cell.kind);
                cell.pet = cell.pet && pets || pile;
            }
        }
        screen
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_change_is_kept_and_taken_back_and_a_bad_line_is_told() {
        let mut kept = KeptOptions::parse("nudist\nnosuch\n!safe_pet\n!time\n");
        let (start, said) = kept.new_game(Locale::En);
        assert_eq!(said, ["Unknown option 'such'."]);
        assert!(!start.options.safe_pet);
        assert_eq!(kept.drawn()[3], ("time".to_string(), false));

        let mut s = AgentSession::new(1).unwrap();
        kept.watch(&s);
        s.world_mut().set_option("safe_pet");
        s.world_mut().set_option("!safe_pet");
        assert!(!kept.note(&s, &[]));
        s.world_mut().set_option("safe_pet");
        assert!(kept.note(&s, &[("time".into(), true)]));
        assert_eq!(kept.text(), "nudist\nnosuch\n");
    }
}
