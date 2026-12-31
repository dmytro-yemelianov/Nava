//! The editor of rule packs in the terminal, and the choice of the rules of a game. The packs
//! are folders of TOML (`docs/rule-packs.md`): a change is written at once, and the pack is
//! checked after each by the crate that builds it.

mod document;
mod fields;
mod keys;
mod messages;
mod ready;
mod rows;
mod shelf;
mod source;
mod twins;
mod typing;
mod view;
mod words;

use crate::frame::{self, Look};
use crossterm::event::{Event, KeyEventKind};
use nava_data::ruleset::Ruleset;
use nava_i18n::{Locale, PackLine};
use nava_pack::InstalledPack;
use rows::{Act, Row, Rows, View};
pub(crate) use shelf::Shelf;
use source::Source;
use std::io::{self, Stdout, Write};
use std::path::PathBuf;
use typing::Typed;

/// The rules she chose for the game.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Chosen {
    Original,
    Pack(PathBuf),
}

/// What the rules of a game are called; `None` for the original's.
pub(crate) fn name(rules: &Ruleset, locale: Locale) -> Option<String> {
    let manifest = &rules.manifest;
    if manifest.id == Ruleset::vanilla().manifest.id {
        return None;
    }
    let ready = words::ready(&manifest.id, locale).map(|(name, _)| name.to_string());
    Some(ready.unwrap_or_else(|| manifest.name.clone()))
}

/// One of the screens opened one from another.
struct Shown {
    view: View,
    /// The chosen row, or the first line shown of a screen that is only read.
    at: usize,
    query: String,
}

struct Editor {
    locale: Locale,
    shelf: Option<Shelf>,
    built: Vec<InstalledPack>,
    /// The pack that is open.
    source: Option<Source>,
    screens: Vec<Shown>,
    rows: Vec<Row>,
    typed: Option<Typed>,
    /// The pack to delete, and the question about it.
    asked: Option<(PathBuf, String)>,
    /// What the last key had to say, until the next.
    said: Option<(String, Look)>,
    chosen: Option<Chosen>,
}

impl Editor {
    fn new(shelf: Option<Shelf>, locale: Locale) -> Editor {
        let mut editor = Editor {
            locale,
            shelf,
            built: Vec::new(),
            source: None,
            screens: Vec::new(),
            rows: Vec::new(),
            typed: None,
            asked: None,
            said: None,
            chosen: None,
        };
        editor.show(View::Shelf);
        editor
    }

    fn rows_of(&self) -> Rows<'_> {
        Rows {
            shelf: self.shelf.as_ref(),
            built: &self.built,
            source: self.source.as_ref(),
            locale: self.locale,
        }
    }

    /// Makes the rows of the last screen anew.
    fn refresh(&mut self) {
        let Some(shown) = self.screens.last() else {
            return;
        };
        if shown.view == View::Shelf {
            let built = self.shelf.as_ref().map(Shelf::installed);
            self.built = built.unwrap_or_default();
        }
        let shown = self.screens.last().expect("the same");
        let rows = self.rows_of().of(&shown.view, &shown.query);
        self.rows = rows;
        let shown = self.screens.last_mut().expect("the same");
        if !shown.view.is_text() {
            shown.at = shown.at.min(self.rows.len().saturating_sub(1));
            if self.rows.get(shown.at).is_some_and(|r| r.heading) {
                self.step(true);
            }
        }
    }

    fn show(&mut self, view: View) {
        let query = String::new();
        self.screens.push(Shown { view, at: 0, query });
        self.refresh();
    }

    /// Closes the last screen; the row that opened it is the chosen one.
    fn back(&mut self) {
        let closed = self.screens.pop().map(|s| s.view);
        if self.screens.len() == 1 {
            // no pack is open among the packs, and nothing of one is undone there
            self.source = None;
        }
        self.refresh();
        let Some(closed) = closed else {
            return;
        };
        let opens = |r: &Row| r.act == Act::Open(closed.clone());
        if let (Some(at), Some(shown)) = (self.rows.iter().position(opens), self.screens.last_mut())
        {
            shown.at = at;
        }
    }

    /// The next row that is not a heading.
    fn step(&mut self, down: bool) {
        let shown = self.screens.last_mut().expect("a screen");
        let row = |i: &usize| !self.rows[*i].heading;
        let to = match down {
            true => (shown.at + 1..self.rows.len()).find(row),
            false => (0..shown.at).rev().find(row),
        };
        shown.at = to.unwrap_or(shown.at);
    }

    fn pack_name(&self) -> String {
        let Some(source) = &self.source else {
            return String::new();
        };
        if let Some((name, _)) = source.ready_words(self.locale) {
            return name.to_string();
        }
        let of = |key| source.manifest(key);
        of("name").or(of("id")).unwrap_or_default().to_string()
    }

    fn say(&mut self, line: PackLine) {
        self.said = Some((line.text(self.locale).into(), Look::Title));
    }

    fn refuse(&mut self, why: impl Into<String>) {
        self.said = Some((messages::on_a_line(&why.into()), Look::Wrong));
    }

    /// What a change of the pack came to.
    fn done(&mut self, done: Result<(), String>) {
        if let Err(why) = done {
            self.refuse(messages::said(&why, self.locale));
        }
        self.refresh();
    }
}

/// Shows the packs until she closes them or chooses the rules of a game; `said` is told first.
pub(crate) fn open(
    stdout: &mut Stdout,
    locale: Locale,
    said: Option<PackLine>,
) -> io::Result<Option<Chosen>> {
    let mut editor = Editor::new(Shelf::open(), locale);
    if let Some(line) = said {
        editor.refuse(line.text(locale));
    }
    loop {
        let (cols, rows) = crate::render::terminal_size();
        let size = frame::room((cols, rows));
        editor.frame(size).draw(stdout, cols)?;
        stdout.flush()?;
        let Event::Key(key) = crate::input::read_event()? else {
            continue;
        };
        if key.kind == KeyEventKind::Press && !editor.key(key, size) {
            frame::clear(stdout)?;
            return Ok(editor.chosen);
        }
    }
}

#[cfg(test)]
mod keep_tests;
#[cfg(test)]
mod tests;
