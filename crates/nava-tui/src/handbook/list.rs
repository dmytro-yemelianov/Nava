//! The list of the handbook: what is typed is searched for, in either language.

use super::{book, Calculator, Go};
use crate::frame::{cut, piece, scrolled, Frame, Line, Look};
use crossterm::event::{KeyCode, KeyEvent};
use nava_handbook::book::{Entry, Kind, Target, Words};
use nava_i18n::{t, Locale};

/// The rows over the list: the title, the warning, the search, the kinds, a blank one.
const HEAD: usize = 6;

/// The kinds the list can be held to; the depths stand with the levels.
const FILTERS: [Option<Kind>; 5] = [
    None,
    Some(Kind::Item),
    Some(Kind::Monster),
    Some(Kind::Artifact),
    Some(Kind::Level),
];

enum Row {
    Calculator(Calculator),
    Entry(&'static Entry),
}

pub(super) struct List {
    locale: Locale,
    query: String,
    filter: usize,
    rows: Vec<Row>,
    at: usize,
    top: usize,
}

impl List {
    pub fn new(query: &str, locale: Locale) -> List {
        let mut list = List {
            locale,
            query: query.to_string(),
            filter: 0,
            rows: Vec::new(),
            at: 0,
            top: 0,
        };
        list.search();
        list
    }

    fn search(&mut self) {
        let kind = FILTERS[self.filter];
        let asked = self.query.trim().to_lowercase();
        let named = |c: &Calculator| c.title(self.locale).to_lowercase().contains(&asked);
        let calculators = Calculator::ALL.into_iter().filter(named);
        let calculators = calculators.filter(|_| kind.is_none()).map(Row::Calculator);
        let found = book().search(&self.query, kind, self.locale);
        self.rows = calculators
            .chain(found.into_iter().map(Row::Entry))
            .collect();
        (self.at, self.top) = (0, 0);
    }

    fn turn(&mut self, by: usize) {
        self.filter = (self.filter + by) % FILTERS.len();
        self.search();
    }

    fn step(&mut self, by: isize, rows: usize) {
        let last = self.rows.len().saturating_sub(1);
        self.at = self.at.saturating_add_signed(by).min(last);
        self.top = scrolled(self.top, self.at, rows, self.rows.len());
    }

    fn chosen(&self) -> Go {
        match self.rows.get(self.at) {
            None => Go::Stay,
            Some(Row::Calculator(which)) => Go::Calculator(*which),
            Some(Row::Entry(e)) => Go::Page(Target {
                kind: e.kind,
                id: e.id.clone(),
            }),
        }
    }

    pub fn key(&mut self, key: KeyEvent, (_, rows): (usize, usize)) -> Go {
        let rows = rows.saturating_sub(HEAD + 1).max(1);
        match key.code {
            KeyCode::Up => self.step(-1, rows),
            KeyCode::Down => self.step(1, rows),
            KeyCode::PageUp => self.step(-(rows as isize), rows),
            KeyCode::PageDown => self.step(rows as isize, rows),
            KeyCode::Home => self.step(isize::MIN, rows),
            KeyCode::End => self.step(isize::MAX, rows),
            KeyCode::Tab | KeyCode::Right => self.turn(1),
            KeyCode::BackTab | KeyCode::Left => self.turn(FILTERS.len() - 1),
            KeyCode::Enter => return self.chosen(),
            KeyCode::Esc if self.query.is_empty() => return Go::Back,
            KeyCode::Esc => {
                self.query.clear();
                self.search();
            }
            KeyCode::Backspace => {
                self.query.pop();
                self.search();
            }
            // as typed: the search knows the names of both languages
            KeyCode::Char(c) if !c.is_control() => {
                self.query.push(c);
                self.search();
            }
            _ => {}
        }
        Go::Stay
    }

    /// The kinds in a line, the one in force marked.
    fn filters(&self, words: Words, cols: usize) -> Line {
        let kinds = words.part("kinds");
        let mut line = Line::new();
        let mut left = cols;
        for (i, kind) in FILTERS.iter().enumerate() {
            let name = kind.map_or(words.get("all"), |k| kinds.get(k.code()));
            let look = match i == self.filter {
                true => Look::Chosen,
                false => Look::Dim,
            };
            if left < 2 {
                break;
            }
            if i > 0 {
                line.push(piece("  ", Look::Plain));
            }
            let name = cut(name, left);
            left = left.saturating_sub(name.chars().count() + 2);
            line.push(piece(name, look));
        }
        line
    }

    fn row(&self, i: usize, words: Words, cols: usize) -> Line {
        let (name, of) = match &self.rows[i] {
            Row::Calculator(which) => (which.title(self.locale), String::new()),
            Row::Entry(e) => {
                let kind = words.part("kind").get(e.kind.code());
                let sub = e.sub(self.locale);
                (e.name(self.locale), format!("{kind}, {sub}"))
            }
        };
        let look = match i == self.at {
            true => Look::Chosen,
            false => Look::Link,
        };
        let name = cut(name, cols);
        // what it is stands in a column of its own, where the name leaves it
        let gap = (cols / 2).saturating_sub(name.chars().count()).max(2);
        let room = cols.saturating_sub(name.chars().count() + gap);
        let of = match room {
            0..=3 => String::new(),
            _ => cut(&of, room),
        };
        vec![
            piece(name, look),
            piece(" ".repeat(gap), Look::Plain),
            piece(of, Look::Dim),
        ]
    }

    pub fn frame(&self, (cols, rows): (usize, usize)) -> Frame {
        let words = Words::of(self.locale);
        let label = format!("{}: ", words.get("search"));
        let count = match self.rows.len() {
            0 => words.get("none").to_string(),
            n => words.with("results", &[&n.to_string()]),
        };
        let typed = cut(&self.query, cols.saturating_sub(label.chars().count() + 1));
        let cursor = label.chars().count() + typed.chars().count();
        let head = vec![
            vec![piece(cut(words.get("title"), cols), Look::Title)],
            vec![piece(cut(words.get("spoiler"), cols), Look::Dim)],
            vec![piece(label, Look::Heading), piece(typed, Look::Plain)],
            self.filters(words, cols),
            vec![piece(cut(&count, cols), Look::Dim)],
            Line::new(),
        ];
        let shown = rows.saturating_sub(HEAD + 1).max(1);
        // the terminal may have grown or shrunk since the last key
        let top = scrolled(self.top, self.at, shown, self.rows.len());
        let seen = top..self.rows.len().min(top + shown);
        let body = seen.map(|i| self.row(i, words, cols)).collect();
        let keys = t("tui.book_list_keys", self.locale).to_string();
        Frame {
            cursor: Some((cursor.min(cols - 1), 2)),
            ..Frame::new(head, body, keys, (cols, rows))
        }
    }
}
