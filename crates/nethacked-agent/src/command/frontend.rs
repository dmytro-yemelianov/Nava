//! What the terminal, the page and the other APIs ask of a session besides a command: the
//! option menu with their own options, an option set by name, and the keys that mean no
//! command.

use nethacked_i18n::Messages;
use nethacked_sim::options::{option_of, NewGameOptions, SetOutcome};
use nethacked_sim::GameEvent;

use crate::command::{Command, Reply};
use crate::kept::{KeptOptions, DRAWN};
use crate::message_types::Said;
use crate::session::AgentSession;

impl AgentSession {
    /// The values of the options this frontend draws; the menu of `O` shows these.
    pub fn set_drawn(&mut self, drawn: Vec<(String, bool)>) {
        self.drawn = drawn;
    }

    /// The values of the drawn options.
    pub fn drawn(&self) -> &[(String, bool)] {
        &self.drawn
    }

    /// Whether the drawn option `name` is on.
    pub fn draws(&self, name: &str) -> bool {
        let kept = self.drawn.iter().find(|(n, _)| n == name).map(|d| d.1);
        let default = DRAWN.iter().find(|(n, _)| *n == name).map(|d| d.1);
        kept.or(default).unwrap_or(false)
    }

    /// Takes the drawn values back from the menu of options while it is up.
    pub(crate) fn sync_drawn(&mut self) {
        if let Some(drawn) = self.world().drawn_options() {
            if !drawn.is_empty() {
                self.drawn = drawn;
            }
        }
    }

    /// `O`, and after `m` C's `#optionsfull`.
    // C: options.c doset_simple
    pub(crate) fn open_options(&mut self) -> Reply {
        let advanced = std::mem::take(&mut self.menu_prefix);
        self.count = 0;
        let drawn = self.drawn.clone();
        self.world_mut().ask_options(&drawn, advanced);
        self.set_last_events(Vec::new());
        Reply::Done {
            events: Vec::new(),
            messages: Vec::new(),
            observation: self.get_observation(),
        }
    }

    /// `#?`: the list of the extended commands.
    // C: cmd.c doextlist
    pub(crate) fn extended_list(&mut self) -> Reply {
        self.world_mut().doextlist();
        self.count = 0;
        self.set_last_events(Vec::new());
        Reply::Done {
            events: Vec::new(),
            messages: Vec::new(),
            observation: self.get_observation(),
        }
    }

    /// Sets an option by name, `name`, `!name` or `name:value`, a drawn one too.
    pub fn set_option(&mut self, statement: &str) -> SetOutcome {
        let not = statement.trim().strip_prefix('!');
        let name = not.unwrap_or(statement.trim());
        if option_of(statement).is_none() && DRAWN.iter().any(|(n, _)| *n == name) {
            if self.drawn.is_empty() {
                self.drawn = DRAWN.iter().map(|&(n, on)| (n.to_string(), on)).collect();
            }
            for (_, on) in self.drawn.iter_mut().filter(|(n, _)| n == name) {
                *on = not.is_none();
            }
            return SetOutcome::done();
        }
        let mut outcome = self.world_mut().set_option(statement);
        outcome.messages = self.tell(outcome.messages, false);
        outcome
    }

    /// Sets an option as a key does: C's line of the option is not said.
    pub(crate) fn set_quietly(&mut self, statement: &str) {
        self.world_mut().set_option(statement);
    }

    /// `lines` that the cursor said as it ended come before those of the command.
    pub(crate) fn said_first(&mut self, lines: Vec<String>) {
        self.cursor_said = self.tell(lines, false);
    }

    /// Puts the lines of [`Self::said_first`] into `reply`.
    pub(crate) fn with_cursor_lines(&mut self, reply: &mut Reply) {
        let mut lines = std::mem::take(&mut self.cursor_said);
        match reply {
            _ if lines.is_empty() => {}
            Reply::Done {
                messages,
                observation,
                ..
            } => {
                let places = observation.page_after.iter_mut();
                let places = places.chain(&mut observation.stop_after);
                places.for_each(|n| *n += lines.len());
                lines.append(messages);
                *messages = lines;
            }
            Reply::Refused { message } => {
                lines.extend((!message.is_empty()).then(|| message.clone()));
                *message = lines.join("  ");
            }
            _ => self.cursor_said = lines,
        }
    }

    /// [`Self::set_option`] by name, which the games this session is reset into keep.
    pub fn set_named_option(&mut self, statement: &str) -> SetOutcome {
        let outcome = self.set_option(statement);
        if outcome.accepted {
            self.named.push(statement);
        }
        outcome
    }

    /// The options of the game this session is reset into: those set by name, then `more`,
    /// which may set what C takes only at the start. `Err` is the setter's complaint of a
    /// statement of `more` it refuses; those kept were accepted and refuse no reset.
    pub fn next_options(&self, more: &[String]) -> Result<(NewGameOptions, KeptOptions), String> {
        let locale = self.world().locale;
        let mut named = self.named.clone();
        let (mut start, _) = named.new_game(locale);
        let mut refused = Vec::new();
        for statement in more {
            let outcome = KeptOptions::read_line(&mut start, statement.trim(), locale);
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

    /// Takes the options a reset session was made with.
    pub fn take_named(&mut self, named: KeptOptions) {
        self.drawn = named.drawn();
        self.named = named;
    }

    /// Space, which C binds to nothing unless `rest_on_space` makes it wait.
    // C: cmd.c commands_init, reset_commands
    pub fn space_key(&mut self) -> Reply {
        self.end_count_mode();
        if self.world().options.rest_on_space {
            return self.command(Command::Wait, &[]);
        }
        self.unknown_key(" ")
    }

    /// A key bound to nothing, `label` being it as C shows it: no count, no prefix and
    /// nothing for `^A` are left, and the line is kept out of `^P`.
    // C: cmd.c rhack
    pub fn unknown_key(&mut self, label: &str) -> Reply {
        self.count = 0;
        self.menu_prefix = false;
        self.counting = false;
        self.world_mut().forget_command();
        let line = Messages::unknown_command(label, self.world().locale);
        self.set_last_events(Vec::new());
        let messages = self.tell(vec![line], false);
        Reply::Done {
            events: Vec::new(),
            messages,
            observation: self.get_observation(),
        }
    }

    /// Escape at the top level: it drops a typed count and `m`, and `^A` has nothing.
    // C: cmd.c get_count, parse, rhack (reset_cmd_vars)
    pub fn escape_key(&mut self) {
        self.count = 0;
        self.menu_prefix = false;
        self.counting = false;
        self.world_mut().forget_command();
    }

    /// The window of `?` at a direction, which a frontend shows before it asks again.
    // C: cmd.c getdir, help_dir
    pub fn direction_help(&self) -> Vec<String> {
        let mut events = Vec::new();
        self.world().clone().no_direction("?", false, &mut events);
        let pages = events.into_iter().filter_map(|e| match e {
            GameEvent::Page { lines, .. } => Some(lines),
            _ => None,
        });
        pages.flatten().collect()
    }

    /// What C says of the key a direction was asked for and that names none.
    // C: cmd.c getdir
    pub(crate) fn stray_direction(&mut self, key: &str) -> Vec<GameEvent> {
        let mut events = Vec::new();
        self.world_mut().no_direction(key, false, &mut events);
        events
    }

    /// `reply`, what the command then did as for a cancel, with the line or the window of
    /// [`Self::stray_direction`]: `before` it, if it was heard already, or after it.
    pub(crate) fn with_stray(
        &mut self,
        mut stray: Vec<GameEvent>,
        before: Option<Said>,
        reply: Reply,
    ) -> Reply {
        let (mut events, reply) = match reply {
            Reply::Done {
                events, messages, ..
            } => (events, self.with_places(messages)),
            // the refusal is a line after it
            Reply::Refused { message } => {
                let line = (!message.is_empty()).then_some(message);
                let lines: Vec<String> = line.into_iter().collect();
                self.remember_lines(&lines);
                let said = Said {
                    lines,
                    ..Said::default()
                };
                (Vec::new(), said)
            }
            other => return other,
        };
        let (first, then) = match before {
            Some(before) => {
                stray.append(&mut events);
                (before, reply)
            }
            None => {
                let after = self.hear(&stray);
                events.append(&mut stray);
                stray = events;
                (reply, after)
            }
        };
        let mut said = first;
        said.extend(then);
        self.set_last_events(stray);
        let messages = self.keep_places(said);
        Reply::Done {
            events: self.last_events.clone(),
            messages,
            observation: self.get_observation(),
        }
    }
}
