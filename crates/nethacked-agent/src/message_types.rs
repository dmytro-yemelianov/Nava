//! The player's message types (`MSGTYPE`) applied to the lines of a step.

use crate::messages::pack_stopping;
use nethacked_sim::options::MessageShow;
use nethacked_sim::GameEvent;

use crate::messages::{paged_messages, Paged};
use crate::session::AgentSession;

/// The lines of a step as the player reads them.
#[derive(Debug, Default)]
pub(crate) struct Said {
    pub(crate) lines: Vec<String>,
    /// For each window, the number of the lines before it.
    pub(crate) pages: Vec<usize>,
    /// The numbers of lines after which the game waits at `--More--`.
    pub(crate) stops: Vec<usize>,
}

impl Said {
    /// `more` after the lines there are.
    pub(crate) fn extend(&mut self, more: Said) {
        let base = self.lines.len();
        self.lines.extend(more.lines);
        self.pages.extend(more.pages.iter().map(|n| base + n));
        self.stops.extend(more.stops.iter().map(|n| base + n));
    }
}

impl AgentSession {
    /// The lines of `events` that the message types leave.
    pub(crate) fn heard(&mut self, events: &[GameEvent]) -> Said {
        let paged = paged_messages(events, self.world().player_id, self.world().locale);
        self.sift(paged)
    }

    /// [`Self::heard`], and its lines into the `^P` ring.
    pub(crate) fn hear(&mut self, events: &[GameEvent]) -> Said {
        let said = self.heard(events);
        self.remember_lines(&said.lines);
        said
    }

    /// Hides, stops at and does not repeat lines as C's `pline` does. An urgent line is
    /// always shown, but may stop.
    // C: pline.c vpline
    pub(crate) fn sift(&mut self, paged: Paged) -> Said {
        let Paged {
            lines,
            before,
            urgent,
            unhidden,
        } = paged;
        let is_urgent = |n: usize, line: &str| urgent.contains(&n) || dies(line);
        let mut said = Said {
            pages: before,
            ..Said::default()
        };
        if self.world().options.screen.message_types.is_empty() {
            self.prevmsg = lines
                .last()
                .cloned()
                .unwrap_or(std::mem::take(&mut self.prevmsg));
            let loud = lines.iter().enumerate();
            let loud = loud.filter(|(n, line)| is_urgent(*n, line));
            self.urgent_said.extend(loud.map(|(_, line)| line.clone()));
            said.lines = lines;
            return said;
        }
        let ends = std::mem::take(&mut said.pages);
        let mut ends = ends.into_iter().peekable();
        for (n, line) in lines.into_iter().enumerate() {
            while ends.next_if(|end| *end <= n).is_some() {
                said.pages.push(said.lines.len());
            }
            let show = self.world().options.message_show(&line, false);
            let hidden = match show {
                MessageShow::Hide => true,
                MessageShow::Norep => line == self.prevmsg,
                MessageShow::Show | MessageShow::Stop => false,
            };
            if hidden && !urgent.contains(&n) && !unhidden.contains(&n) {
                self.ring.push_hidden(line);
                continue;
            }
            self.prevmsg.clone_from(&line);
            if is_urgent(n, &line) {
                self.urgent_said.push(line.clone());
            }
            said.lines.push(line);
            if show == MessageShow::Stop {
                said.stops.push(said.lines.len());
            }
        }
        said.pages.extend(ends.map(|_| said.lines.len()));
        said
    }

    /// The top-line pages of `lines` as they are shown: [`pack_messages`] with the
    /// waits of the message types `stop`.
    pub fn pack_shown(&self, lines: &[String], width: usize) -> Vec<String> {
        let options = &self.world().options;
        let stops = |line: &String| options.message_show(line, false) == MessageShow::Stop;
        let at: Vec<usize> = (1..=lines.len())
            .filter(|&n| stops(&lines[n - 1]))
            .collect();
        pack_stopping(lines, &at, width, self.world().locale)
    }

    /// What is still shown of the pages `rest`, not yet read, after an escape at
    /// `--More--`: from the first that holds an urgent line of the last command.
    // C: win/tty/topl.c update_topl, wintty.c tty_putstr (ATR_URGENT)
    pub fn after_escape(&self, rest: &[String]) -> Vec<String> {
        // a long line is cut over pages; its start says which page it begins
        let head = |line: &String| line.chars().take(20).collect::<String>();
        let urgent: Vec<String> = self.urgent_said.iter().map(head).collect();
        let at = rest
            .iter()
            .position(|p| urgent.iter().any(|u| p.contains(u)));
        at.map_or_else(Vec::new, |i| rest[i..].to_vec())
    }

    /// Lines the session says itself, through the message types and into the `^P` ring;
    /// `unhidden` ones are never hidden.
    pub(crate) fn tell(&mut self, lines: Vec<String>, unhidden: bool) -> Vec<String> {
        let mut paged = Paged::plain(lines);
        paged.unhidden = (0..paged.lines.len()).filter(|_| unhidden).collect();
        let said = self.sift(paged);
        self.stop_after = said.stops;
        self.remember_lines(&said.lines);
        said.lines
    }
}

/// A line that ends an Escape's silence by its first words.
// C: win/tty/topl.c update_topl (`strncmp(bp, "You die", 7)`)
fn dies(line: &str) -> bool {
    // typed: topl.c:266
    ["You die", "Ви помираєте", "Ви гинете"]
        .iter()
        .any(|start| line.starts_with(start))
}
