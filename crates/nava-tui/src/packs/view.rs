//! How a screen of the editor is drawn.

use super::rows::{Act, Row, View};
use super::source::Source;
use super::typing::{Into, Typed};
use super::{fields::groups, words, Editor};
use crate::frame::{cut, piece, wrapped, Frame, Line, Look};
use nava_i18n::{Messages, PackLine};

type Size = (usize, usize);

fn indented(text: &str, cols: usize, look: Look) -> Vec<Line> {
    let lines = text.split('\n').flat_map(|l| wrapped(l, cols - 4));
    lines
        .map(|l| vec![piece(format!("    {l}"), look)])
        .collect()
}

impl View {
    /// The columns of the labels: the numbers' are sentences, the entries' a word or two.
    fn labels(&self, cols: usize) -> usize {
        match self {
            View::Group(_) => cols * 3 / 4,
            View::Entry(..) => cols * 3 / 8,
            View::Table(_) => cols / 2,
            View::Pack => cols / 2,
            View::Shelf | View::Check | View::Differences => cols,
        }
    }

    /// A screen that is only read.
    pub(super) fn is_text(&self) -> bool {
        matches!(self, View::Check | View::Differences)
    }

    fn keys(&self) -> PackLine {
        use super::fields::Table;
        match self {
            View::Shelf => PackLine::ListKeys,
            View::Table(Table::Roles) | View::Pack => PackLine::PackKeys,
            View::Table(_) => PackLine::TableKeys,
            View::Group(_) | View::Entry(..) => PackLine::RowKeys,
            View::Check | View::Differences => PackLine::ReadKeys,
        }
    }
}

impl Editor {
    fn title(&self) -> String {
        let rows = self.rows_of();
        let titles = self.screens.iter().map(|s| match &s.view {
            View::Shelf => PackLine::Title.text(self.locale).to_string(),
            View::Pack => self.pack_name(),
            View::Group(at) => words::group(&groups()[*at].name, "", self.locale).0,
            View::Table(table) => words::table(table.code(), self.locale),
            View::Entry(table, name) => {
                let source = self.source.as_ref();
                source.map_or(name.clone(), |s| rows.entry_name(s, *table, name))
            }
            View::Check => PackLine::Check.text(self.locale).into(),
            View::Differences => PackLine::Differences.text(self.locale).into(),
        });
        titles.collect::<Vec<_>>().join(" › ")
    }

    /// Under the title: a line being typed, what was said, the errors, or what to do here.
    fn under_title(&self, cols: usize) -> Line {
        if let Some((_, question)) = &self.asked {
            return vec![piece(cut(question, cols), Look::Title)];
        }
        let prompt = |typed: &Typed, prompt: PackLine| {
            let prompt = format!("{} ", prompt.text(self.locale));
            let room = cols.saturating_sub(prompt.chars().count());
            let mut line = vec![piece(cut(&prompt, cols), Look::Title)];
            line.extend(typed.line(room));
            line
        };
        if let Some((said, look)) = &self.said {
            return vec![piece(cut(said, cols), *look)];
        }
        match self.typed.as_ref().map(|t| (t, &t.into)) {
            Some((typed, Into::Pack(_))) => return prompt(typed, PackLine::NewName),
            Some((typed, Into::Entry(..))) => return prompt(typed, PackLine::NewEntry),
            _ => {}
        }
        let shown = self.screens.last().expect("a screen");
        if !shown.query.is_empty() {
            return vec![piece(cut(&format!("> {}", shown.query), cols), Look::Link)];
        }
        let errors = |s: &Source| (s.report.errors.len(), s.report.warnings.len());
        let found = self.source.as_ref().map(errors);
        match (&shown.view, found) {
            (View::Shelf | View::Check, _) => Line::new(),
            (_, Some((errors, warnings))) if errors > 0 => {
                let found = Messages::pack_found(errors, warnings, self.locale);
                vec![piece(cut(&found, cols), Look::Wrong)]
            }
            (View::Table(_), _) => {
                let hint = PackLine::ChangedFirst.text(self.locale);
                vec![piece(cut(hint, cols), Look::Dim)]
            }
            _ => Line::new(),
        }
    }

    /// The lines of a row, the label at the left and the value beside it.
    fn row(&self, row: &Row, chosen: bool, cols: usize) -> Vec<Line> {
        let view = &self.screens.last().expect("a screen").view;
        let left = view.labels(cols).max(8);
        let look = match (&row.act, row.heading, chosen) {
            (_, true, _) => Look::Heading,
            (_, _, true) => Look::Chosen,
            (Act::None | Act::Value(..), ..) => Look::Plain,
            _ => Look::Link,
        };
        let labels = match (left == cols, row.heading) {
            (true, _) | (_, true) => wrapped(&row.label, cols),
            _ => wrapped(&row.label, left - 2),
        };
        let mut lines: Vec<Line> = labels.into_iter().map(|l| vec![piece(l, look)]).collect();
        let room = cols - left.min(cols);
        let first = &mut lines[0];
        let pad = left.saturating_sub(first[0].text.chars().count());
        let typed = self.typed.as_ref().filter(|t| {
            chosen && matches!((&t.into, &row.act), (Into::Value(a, _), Act::Value(b, _)) if a == b)
        });
        if let Some(typed) = typed {
            first.push(piece(" ".repeat(pad), Look::Plain));
            first.extend(typed.line(room));
        } else if room > 0 && !(row.value.is_empty() && row.note.is_empty()) {
            let whole = row.value.replace('\n', " ");
            let value = cut(&whole, room);
            if chosen && value != whole {
                lines.extend(indented(&whole, cols, Look::Dim));
            }
            let first = &mut lines[0];
            let free = room - value.chars().count();
            let gap = if value.is_empty() { "" } else { "  " };
            let note = format!("{gap}{}", row.note);
            first.push(piece(" ".repeat(pad), Look::Plain));
            first.push(piece(value, Look::Link));
            match note.chars().count() <= free {
                true => first.push(piece(note, Look::Dim)),
                false => {
                    let note = wrapped(&row.note, cols - 4).into_iter();
                    lines.extend(note.map(|l| vec![piece(format!("    {l}"), Look::Dim)]));
                }
            }
        }
        for wrong in &row.wrong {
            lines.extend(indented(wrong, cols, Look::Wrong));
        }
        if (chosen || view.is_text()) && !row.about.is_empty() {
            lines.extend(indented(&row.about, cols, Look::Dim));
        }
        lines
    }

    /// All the lines under the title, and those of the chosen row.
    pub(super) fn body(&self, cols: usize) -> (Vec<Line>, (usize, usize)) {
        let shown = self.screens.last().expect("a screen");
        let mut lines = Vec::new();
        let mut chosen = (0, 0);
        for (i, row) in self.rows.iter().enumerate() {
            if row.heading && i > 0 {
                lines.push(Line::new());
            }
            let is = i == shown.at && !shown.view.is_text();
            let from = lines.len();
            lines.extend(self.row(row, is, cols));
            if is {
                chosen = (from, lines.len() - 1);
            }
        }
        if self.rows.is_empty() {
            let nothing = PackLine::NothingFound.text(self.locale);
            lines.push(vec![piece(cut(nothing, cols), Look::Dim)]);
        }
        (lines, chosen)
    }

    /// The rows of the terminal between the title and the keys.
    pub(super) fn room((_, rows): Size) -> usize {
        rows.saturating_sub(4).max(1)
    }

    pub(super) fn frame(&self, (cols, rows): Size) -> Frame {
        let shown = self.screens.last().expect("a screen");
        let title = cut(&self.title(), cols);
        let head = vec![
            vec![piece(title, Look::Title)],
            self.under_title(cols),
            Line::new(),
        ];
        let (lines, (from, to)) = self.body(cols);
        let room = Self::room((cols, rows));
        let most = lines.len().saturating_sub(room);
        let top = match shown.view.is_text() {
            true => shown.at.min(most),
            // the chosen row in the middle, whole if it fits
            false => {
                let middle = ((from + to) / 2).saturating_sub(room / 2);
                middle
                    .max((to + 1).saturating_sub(room))
                    .min(from)
                    .min(most)
            }
        };
        let body = lines.into_iter().skip(top).take(room).collect();
        let keys = match self.typed {
            Some(_) => PackLine::TypeKeys,
            None => shown.view.keys(),
        };
        Frame::new(head, body, keys.text(self.locale).into(), (cols, rows))
    }
}
