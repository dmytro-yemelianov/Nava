//! A page of the handbook, or a calculator's answer: its lines, and the way from link to link.

use super::Go;
use crate::frame::{broken, piece, wrapped, Frame, Line, Look};
use crate::render::color_for;
use crossterm::event::{KeyCode, KeyEvent};
use nava_handbook::book::{Page, Part, Section, Target, Words};
use nava_i18n::{t, Locale};

pub(super) struct Reader {
    locale: Locale,
    title: String,
    /// What stands under the title: the other name, or what an answer says.
    under: String,
    glyph: Option<(String, u8)>,
    sections: Vec<Section>,
    top: usize,
    /// The link that Enter follows, by its number on the page.
    at: Option<usize>,
}

/// The lines of a page at one width, and for every link its first line and its target.
struct Laid {
    lines: Vec<Vec<(String, Look, Option<usize>)>>,
    links: Vec<(usize, Target)>,
}

/// C's colours by the names of the handbook's data, as `include/color.h` numbers them.
fn color_index(name: &str) -> u8 {
    const NAMES: [&str; 16] = [
        "black",
        "red",
        "green",
        "brown",
        "blue",
        "magenta",
        "cyan",
        "gray",
        "none",
        "orange",
        "bright_green",
        "yellow",
        "bright_blue",
        "bright_magenta",
        "bright_cyan",
        "white",
    ];
    let at = NAMES.iter().position(|n| *n == name);
    at.unwrap_or(7) as u8
}

impl Laid {
    fn text(&mut self, text: &str, look: Look, indent: usize, cols: usize) {
        for line in wrapped(text, cols - indent) {
            let text = format!("{:indent$}{line}", "");
            self.lines.push(vec![(text, look, None)]);
        }
    }

    /// `parts` after `lead` (a label or a dash); the lines after the first stand deeper.
    fn parts(&mut self, lead: &str, parts: &[Part], indent: usize, cols: usize) {
        let mut cells: Vec<(char, Option<usize>)> = lead.chars().map(|c| (c, None)).collect();
        for part in parts {
            let link = part.to.as_ref().map(|to| {
                self.links.push((usize::MAX, to.clone()));
                self.links.len() - 1
            });
            cells.extend(part.text.chars().map(|c| (c, link)));
        }
        let deep = indent + 2;
        for (i, line) in broken(&cells, cols - deep).into_iter().enumerate() {
            let margin = if i == 0 { indent } else { deep };
            let mut out = vec![(" ".repeat(margin), Look::Plain, None)];
            for run in line.chunk_by(|a, b| a.1 == b.1) {
                let link = run[0].1;
                if let Some(link) = link {
                    let first = &mut self.links[link].0;
                    *first = (*first).min(self.lines.len());
                }
                let look = link.map_or(Look::Plain, |_| Look::Link);
                out.push((run.iter().map(|(c, _)| c).collect(), look, link));
            }
            self.lines.push(out);
        }
    }

    fn section(&mut self, s: &Section, depth: usize, cols: usize) {
        let indent = depth * 2;
        self.lines.push(Vec::new());
        if !s.title.is_empty() {
            self.text(&s.title, Look::Heading, indent, cols);
        }
        if let Some(note) = &s.note {
            self.text(note, Look::Dim, indent, cols);
        }
        for (label, parts) in &s.rows {
            self.parts(&format!("{label}: "), parts, indent, cols);
        }
        for parts in &s.list {
            self.parts("- ", parts, indent, cols);
        }
        for inner in &s.sections {
            self.section(inner, depth + 1, cols);
        }
    }
}

impl Reader {
    pub fn of_page(page: Page, locale: Locale) -> Reader {
        let kind = Words::of(locale).part("kind").get(page.kind.code());
        let color = page.color.as_deref().map_or(7, color_index);
        let mut reader = Reader::answer(
            page.title,
            format!("{kind}, {}", page.other),
            page.sections,
            locale,
        );
        reader.glyph = page.glyph.map(|g| (g, color));
        reader
    }

    pub fn answer(title: String, under: String, sections: Vec<Section>, locale: Locale) -> Reader {
        Reader {
            locale,
            title,
            under,
            glyph: None,
            sections,
            top: 0,
            at: None,
        }
    }

    fn laid(&self, cols: usize) -> Laid {
        let mut laid = Laid {
            lines: Vec::new(),
            links: Vec::new(),
        };
        let glyph = self.glyph.iter();
        let mut title: Vec<_> = glyph
            .map(|(g, color)| (format!("{g} "), Look::Glyph(color_for(*color)), None))
            .collect();
        let mut names = wrapped(&self.title, cols - 2).into_iter();
        title.extend(names.next().map(|line| (line, Look::Title, None)));
        laid.lines.push(title);
        laid.lines
            .extend(names.map(|line| vec![(line, Look::Title, None)]));
        laid.text(&self.under, Look::Dim, 0, cols);
        for s in &self.sections {
            laid.section(s, 0, cols);
        }
        laid
    }

    /// The link nearest below the chosen one (or above it): on another line, seen or next.
    fn neighbour(&self, laid: &Laid, seen: std::ops::Range<usize>, down: bool) -> Option<usize> {
        let now = self.at.map(|at| laid.links[at].0);
        let now = now.filter(|line| seen.contains(line));
        let lines = laid.links.iter().map(|(line, _)| *line).enumerate();
        let mut near = lines.filter(|(_, line)| seen.contains(line));
        match (down, now) {
            (true, None) => near.next(),
            (true, Some(now)) => near.find(|(_, line)| *line > now),
            (false, now) => {
                let mut above = near.filter(|(_, line)| now.is_none_or(|now| *line < now));
                above.next_back()
            }
        }
        .map(|(i, _)| i)
    }

    /// The next link of the page, wherever it is, or the one before; the page follows it.
    fn hop(&mut self, laid: &Laid, on: bool, rows: usize) {
        let last = laid.links.len().checked_sub(1);
        let Some(last) = last else { return };
        let shown = |i: &usize| laid.links[*i].0 >= self.top;
        let to = match (self.at, on) {
            (Some(at), true) => (at + 1).min(last),
            (Some(at), false) => at.saturating_sub(1),
            (None, _) => (0..=last).find(shown).unwrap_or(last),
        };
        self.at = Some(to);
        self.top = super::frame::scrolled(self.top, laid.links[to].0, rows, laid.lines.len());
    }

    pub fn key(&mut self, key: KeyEvent, (cols, rows): (usize, usize)) -> Go {
        let laid = self.laid(cols);
        let rows = rows - 1;
        let most = laid.lines.len().saturating_sub(rows);
        let seen = self.top..self.top + rows;
        match key.code {
            KeyCode::Down | KeyCode::Up => {
                let down = key.code == KeyCode::Down;
                match self.neighbour(&laid, seen, down) {
                    Some(link) => self.at = Some(link),
                    None if down => self.top = (self.top + 1).min(most),
                    None => self.top = self.top.saturating_sub(1),
                }
            }
            KeyCode::Tab | KeyCode::Right => self.hop(&laid, true, rows),
            KeyCode::BackTab | KeyCode::Left => self.hop(&laid, false, rows),
            KeyCode::PageDown | KeyCode::Char(' ') => {
                (self.top, self.at) = ((self.top + rows - 1).min(most), None);
            }
            KeyCode::PageUp => (self.top, self.at) = (self.top.saturating_sub(rows - 1), None),
            KeyCode::Home => (self.top, self.at) = (0, None),
            KeyCode::End => (self.top, self.at) = (most, None),
            KeyCode::Enter => {
                if let Some(at) = self.at {
                    return Go::Page(laid.links[at].1.clone());
                }
            }
            KeyCode::Esc | KeyCode::Backspace => return Go::Back,
            _ => {}
        }
        Go::Stay
    }

    pub fn frame(&self, (cols, rows): (usize, usize)) -> Frame {
        let laid = self.laid(cols);
        let top = self.top.min(laid.lines.len().saturating_sub(rows - 1));
        let dressed = |(text, look, link): (String, Look, Option<usize>)| match link {
            Some(_) if link == self.at => piece(text, Look::Chosen),
            _ => piece(text, look),
        };
        let lines = laid.lines.into_iter().skip(top).take(rows - 1);
        let body = lines.map(|l| l.into_iter().map(dressed).collect::<Line>());
        let keys = t("tui.book_page_keys", self.locale).to_string();
        Frame::new(Vec::new(), body.collect(), keys, (cols, rows))
    }
}
