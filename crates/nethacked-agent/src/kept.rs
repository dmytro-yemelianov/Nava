//! The options a frontend keeps for the next game: statements of C's config file, one a
//! line. The engine's setter reads them; the few that only draw the screen are read here.

use nethacked_sim::options::{option_of, NewGameOptions};
use nethacked_sim::SimulationWorld;
use nethacked_types::Locale;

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

/// The kept statements, and the values the game had when they were last compared.
#[derive(Debug, Default, Clone)]
pub struct KeptOptions {
    lines: Vec<String>,
    seen: Vec<(&'static str, Option<String>)>,
}

impl KeptOptions {
    pub fn parse(text: &str) -> Self {
        let lines = text.lines().map(str::trim);
        let lines = lines.filter(|l| !l.is_empty() && !l.starts_with('#'));
        Self {
            lines: lines.map(String::from).collect(),
            seen: Vec::new(),
        }
    }

    /// Keeps `statement` as it stands.
    pub fn push(&mut self, statement: &str) {
        self.lines.push(statement.trim().to_string());
    }

    pub fn text(&self) -> String {
        self.lines.iter().map(|l| format!("{l}\n")).collect()
    }

    /// The options of a new game, and what the setter says of the lines it refuses.
    // C: cfgfiles.c read_config_file
    pub fn new_game(&self, locale: Locale) -> (NewGameOptions, Vec<String>) {
        let mut start = NewGameOptions::default();
        let mut said = Vec::new();
        for line in self.lines.iter().filter(|l| drawn_statement(l).is_none()) {
            // typed: the statement of a config file, cfgfiles.c cnf_line_AUTOPICKUP_EXCEPTION
            let exception = line
                .strip_prefix("autopickup_exception")
                .and_then(|rest| rest.trim_start().strip_prefix([':', '=']));
            let outcome = match exception {
                Some(mapping) => start.add_exception_in(mapping.trim(), locale),
                None => start.set_in(line, locale),
            };
            said.extend(outcome.messages);
        }
        (start, said)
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
    pub fn watch(&mut self, world: &SimulationWorld) {
        self.seen = world.option_statements();
    }

    /// Keeps what changed since [`Self::watch`] or the last call, and the drawn values;
    /// true if the text differs.
    pub fn note(&mut self, world: &SimulationWorld, drawn: &[(String, bool)]) -> bool {
        let before = sorted(&self.lines);
        let now = world.option_statements();
        for (name, statement) in &now {
            if self.seen.iter().any(|(n, s)| n == name && s == statement) {
                continue;
            }
            self.lines.retain(|l| option_of(l) != Some(*name));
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

        let mut world = SimulationWorld::new_with_seed(1);
        kept.watch(&world);
        world.set_option("safe_pet");
        world.set_option("!safe_pet");
        assert!(!kept.note(&world, &[]));
        world.set_option("safe_pet");
        assert!(kept.note(&world, &[("time".into(), true)]));
        assert_eq!(kept.text(), "nudist\nnosuch\n");
    }
}
