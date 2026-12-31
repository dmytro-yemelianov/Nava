//! What a page is made of, and what its makers share.

use super::{Book, Kind, Row, Words};
use nava_types::Locale;
use serde_json::Value;

/// Where a link leads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub kind: Kind,
    pub id: String,
}

/// A piece of a line; a link where it has a target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Part {
    pub text: String,
    pub to: Option<Target>,
}

/// A piece of a line that leads nowhere.
pub fn plain(text: impl Into<String>) -> Part {
    Part {
        text: text.into(),
        to: None,
    }
}

pub(super) fn link(kind: Kind, id: &str, text: String) -> Part {
    let id = id.to_string();
    Part {
        text,
        to: Some(Target { kind, id }),
    }
}

/// In the order it is read: the title, the note, the rows with their labels, the list and
/// the sections inside.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Section {
    pub title: String,
    pub note: Option<String>,
    pub rows: Vec<(String, Vec<Part>)>,
    pub list: Vec<Vec<Part>>,
    pub sections: Vec<Section>,
}

impl Section {
    /// `None` when there is nothing under the title.
    pub(super) fn filled(self) -> Option<Section> {
        let empty = self.note.is_none()
            && self.rows.is_empty()
            && self.list.is_empty()
            && self.sections.is_empty();
        (!empty).then_some(self)
    }
}

/// An entry of the handbook in one language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    pub kind: Kind,
    pub id: String,
    pub title: String,
    /// The name in the other language.
    pub other: String,
    pub glyph: Option<String>,
    /// C's name of the glyph's colour.
    pub color: Option<String>,
    pub sections: Vec<Section>,
}

pub(super) fn other(locale: Locale) -> Locale {
    match locale {
        Locale::En => Locale::Uk,
        Locale::Uk => Locale::En,
    }
}

pub(super) fn text<'a>(row: &'a Row, key: &str) -> Option<&'a str> {
    row.get(key).and_then(Value::as_str)
}

pub(super) fn number(row: &Row, key: &str) -> Option<i64> {
    row.get(key).and_then(Value::as_i64)
}

/// The codes under `key`; none where the field is absent.
pub(super) fn codes<'a>(row: &'a Row, key: &str) -> Vec<&'a str> {
    let list = row.get(key).and_then(Value::as_array);
    list.into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect()
}

pub(super) fn name(row: &Row, locale: Locale) -> String {
    said(&row["name"], locale).expect("a name")
}

/// A pair of the two languages, in `locale`.
pub(super) fn said(pair: &Value, locale: Locale) -> Option<String> {
    Some(pair[locale.code()].as_str()?.to_string())
}

/// A page being made: the book, the language and its words.
pub(super) struct Asked<'a> {
    pub book: &'a Book,
    pub locale: Locale,
    pub words: Words,
    /// The labels of the rows and the titles of the sections.
    pub f: Words,
    pub sec: Words,
}

impl<'a> Asked<'a> {
    pub fn new(book: &'a Book, locale: Locale) -> Self {
        let words = Words::of(locale);
        Asked {
            book,
            locale,
            words,
            f: words.part("f"),
            sec: words.part("sec"),
        }
    }

    pub fn word(&self, group: &str, code: &str) -> String {
        self.book.word(group, code, self.locale).to_string()
    }

    pub fn all(&self, group: &str, codes: &[&str]) -> String {
        let words: Vec<String> = codes.iter().map(|c| self.word(group, c)).collect();
        words.join(", ")
    }

    pub fn link(&self, kind: Kind, id: &str) -> Part {
        let name = self.book.name(kind, id, self.locale);
        link(kind, id, name.unwrap_or_else(|| panic!("no {kind:?} {id}")))
    }

    /// A row of label `key`, or nothing where the text is empty.
    pub fn row(&self, key: &str, text: Option<String>) -> Option<(String, Vec<Part>)> {
        let text = text.filter(|t| !t.is_empty())?;
        Some((self.f.get(key).to_string(), vec![plain(text)]))
    }

    pub fn section(&self, key: &str) -> Section {
        Section {
            title: self.sec.get(key).to_string(),
            ..Default::default()
        }
    }

    pub fn rows(
        &self,
        key: &str,
        rows: impl IntoIterator<Item = Option<(String, Vec<Part>)>>,
    ) -> Option<Section> {
        let rows = rows.into_iter().flatten().collect();
        let section = Section {
            rows,
            ..self.section(key)
        };
        section.filled()
    }

    /// The hand-written sentence on what an item or an artifact does.
    pub fn note(&self, group: &str, id: &str) -> Option<Section> {
        let mut section = self.section("note");
        let note = &self.book.notes[group][id];
        match said(note, self.locale) {
            Some(sentence) => {
                let by = |key: &str| note[key].as_str().unwrap_or_default();
                let checked = [by("checked_by"), by("checked")];
                section.list = vec![vec![plain(sentence)]];
                section.note = Some(self.words.with("checked", &checked));
            }
            None => section.note = Some(self.words.get("noNote").to_string()),
        }
        Some(section)
    }
}
