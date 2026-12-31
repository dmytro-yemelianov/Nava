//! The handbook as pages to read in a terminal: what `web/handbook` shows, from the same
//! files and in the same words. `tests/book.rs` and `web/handbook/pages.test.mjs` hold the
//! two to one text.

mod level;
mod order;
mod page;
mod rates;
mod search;
mod things;
mod words;

pub use order::key as order_key;
pub use page::{plain, Page, Part, Section, Target};
pub use search::Entry;
pub use words::Words;

use nava_types::Locale;
use page::Asked;
use serde_json::{Map, Value};
use std::collections::HashMap;

/// What an entry of the handbook is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    Item,
    Monster,
    Artifact,
    Level,
    /// A depth of the main dungeon; it is listed with the levels.
    Depth,
}

impl Kind {
    pub const ALL: [Kind; 5] = [
        Kind::Item,
        Kind::Monster,
        Kind::Artifact,
        Kind::Level,
        Kind::Depth,
    ];

    /// The key of the kind in the words of the page.
    pub fn code(self) -> &'static str {
        match self {
            Kind::Item => "item",
            Kind::Monster => "monster",
            Kind::Artifact => "artifact",
            Kind::Level => "level",
            Kind::Depth => "depth",
        }
    }
}

macro_rules! data {
    ($name:literal) => {
        parsed(include_str!(concat!("../../../../web/handbook/", $name)))
    };
}

fn parsed(text: &str) -> Value {
    serde_json::from_str(text).expect("a file of the handbook")
}

pub(crate) type Row = Map<String, Value>;

/// A list of the entries of one kind, in the file's order.
#[derive(Default)]
struct Table {
    rows: Vec<Row>,
    at: HashMap<String, usize>,
}

impl Table {
    /// The rows of `list` that have a name, by their field `key`.
    fn new(list: &Value, key: &str) -> Table {
        let mut table = Table::default();
        for row in list.as_array().expect("a list") {
            let row = row.as_object().expect("an entry");
            // C's spare looks have no name and are not listed
            if row.get("name").is_some_and(Value::is_null) {
                continue;
            }
            let id = row[key].as_str().expect("an id").to_string();
            table.at.insert(id, table.rows.len());
            table.rows.push(row.clone());
        }
        table
    }

    fn get(&self, id: &str) -> Option<&Row> {
        self.at.get(id).map(|&i| &self.rows[i])
    }
}

/// The handbook's data, read once.
pub struct Book {
    items: Table,
    monsters: Table,
    artifacts: Table,
    levels: Table,
    words: Value,
    ways: Value,
    counts: rates::Counts,
    notes: Value,
    entries: Vec<Entry>,
}

impl Default for Book {
    fn default() -> Self {
        Self::new()
    }
}

impl Book {
    pub fn new() -> Book {
        let ways = data!("data/ways.json");
        let mut book = Book {
            items: Table::new(&data!("data/items.json")["items"], "id"),
            monsters: Table::new(&data!("data/monsters.json")["monsters"], "id"),
            artifacts: Table::new(&data!("data/artifacts.json")["artifacts"], "id"),
            levels: Table::new(&ways["levels"], "level"),
            words: data!("data/words.json")["words"].take(),
            counts: rates::Counts::new(&data!("data/counts.json")),
            ways,
            notes: data!("notes.json"),
            entries: Vec::new(),
        };
        book.entries = search::entries(&book);
        book
    }

    /// Everything there is a page of.
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// The label of `code` in `group`, in `locale`.
    pub fn word(&self, group: &str, code: &str, locale: Locale) -> &str {
        let label = &self.words[group][code][locale.code()];
        label
            .as_str()
            .unwrap_or_else(|| panic!("no word for {group} {code}"))
    }

    /// The codes of `group` with their labels.
    pub fn group(&self, group: &str, locale: Locale) -> Vec<(String, String)> {
        let words = self.words[group].as_object().expect("a group of words");
        let label = |word: &Value| word[locale.code()].as_str().expect("a word").to_string();
        words.iter().map(|(c, w)| (c.clone(), label(w))).collect()
    }

    /// The armour worn as `slot`: id and name, by name.
    pub fn armour(&self, slot: &str, locale: Locale) -> Vec<(String, String)> {
        let worn = |row: &&Row| {
            page::text(row, "class") == Some("armor") && page::text(row, "armor_slot") == Some(slot)
        };
        let named = |row: &Row| {
            (
                row["id"].as_str().expect("an id").to_string(),
                page::name(row, locale),
            )
        };
        let mut found: Vec<_> = self.items.rows.iter().filter(worn).map(named).collect();
        found.sort_by_cached_key(|(_, name)| order::key(name));
        found
    }

    fn table(&self, kind: Kind) -> &Table {
        match kind {
            Kind::Item => &self.items,
            Kind::Monster => &self.monsters,
            Kind::Artifact => &self.artifacts,
            Kind::Level | Kind::Depth => &self.levels,
        }
    }

    /// The name of an entry; `None` where there is no such one.
    pub fn name(&self, kind: Kind, id: &str, locale: Locale) -> Option<String> {
        match kind {
            Kind::Depth => {
                self.counts.depth(id)?;
                Some(Words::of(locale).with("depthTitle", &[id]))
            }
            Kind::Level => {
                self.levels.get(id)?;
                Some(self.word("level", id, locale).to_string())
            }
            _ => Some(page::name(self.table(kind).get(id)?, locale)),
        }
    }

    /// The page of an entry; `None` where there is no such one.
    pub fn page(&self, kind: Kind, id: &str, locale: Locale) -> Option<Page> {
        let title = self.name(kind, id, locale)?;
        let ask = Asked::new(self, locale);
        let mut sections = match kind {
            Kind::Item => things::item(&ask, id),
            Kind::Monster => things::monster(&ask, id),
            Kind::Artifact => things::artifact(&ask, id),
            Kind::Level => level::sections(&ask, id),
            Kind::Depth => rates::depth(&ask, id),
        };
        if matches!(kind, Kind::Item | Kind::Monster | Kind::Artifact) {
            sections.push(rates::of_thing(&ask, kind, id));
        }
        let row = self.table(kind).get(id);
        let field = |key: &str| Some(page::text(row?, key)?.to_string());
        Some(Page {
            kind,
            id: id.to_string(),
            other: self.name(kind, id, page::other(locale))?,
            title,
            glyph: field("glyph"),
            color: field("color"),
            sections: sections.into_iter().flatten().collect(),
        })
    }
}
