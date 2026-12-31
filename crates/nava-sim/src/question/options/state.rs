//! What the menu of options keeps between its questions, as the last name of its `Then`.

/// Where the menu is, and the values of the options a frontend draws.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(super) struct State {
    /// C `gs.simple_options_help`: each option has its description.
    pub help: bool,
    /// The options of `#optionsfull`.
    pub advanced: bool,
    /// Those options were reached from `O`'s menu, which is gone back to (C `doset` returns).
    pub from_simple: bool,
    /// The option whose values the menu lists.
    pub sub: Option<String>,
    pub drawn: Vec<(String, bool)>,
    /// The colour picked for a new pattern.
    pub color: u8,
    /// The new pattern, while its menus ask what it does.
    pub pattern: String,
}

impl State {
    pub(super) fn write(&self) -> String {
        let sub = self.sub.as_deref().unwrap_or_default();
        let mut out = format!(
            "@{};{};{};{};{sub}",
            self.help, self.advanced, self.from_simple, self.color
        );
        for (name, on) in &self.drawn {
            out.push_str(&format!(";{name}={on}"));
        }
        // the last, on a line of its own: it may hold any character of a line
        if !self.pattern.is_empty() {
            out.push_str(&format!("\n{}", self.pattern));
        }
        out
    }

    pub(super) fn read(text: &str) -> Self {
        let (text, pattern) = text.split_once('\n').unwrap_or((text, ""));
        let mut fields = text.trim_start_matches('@').split(';');
        let help = fields.next() == Some("true");
        let advanced = fields.next() == Some("true");
        let from_simple = fields.next() == Some("true");
        let color = fields.next().and_then(|c| c.parse().ok());
        let sub = fields.next().filter(|s| !s.is_empty()).map(String::from);
        let drawn = fields
            .filter_map(|f| f.split_once('='))
            .map(|(name, on)| (name.to_string(), on == "true"))
            .collect();
        Self {
            help,
            advanced,
            from_simple,
            sub,
            drawn,
            color: color.unwrap_or(0),
            pattern: pattern.to_string(),
        }
    }

    pub(super) fn flip(&mut self, name: &str) {
        for (_, on) in self.drawn.iter_mut().filter(|(n, _)| n == name) {
            *on = !*on;
        }
    }
}
