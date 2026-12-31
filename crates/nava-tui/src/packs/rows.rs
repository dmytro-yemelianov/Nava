//! What stands on each screen of the editor, a row for each thing that can be opened, changed
//! or read.

use super::fields::{fields, groups, original, Kind, Table};
use super::messages::{on_a_line, said};
use super::ready::ready;
use super::shelf::Shelf;
use super::source::{Place, Source};
use super::words;
use nava_i18n::{Locale, Messages, PackLine};
use nava_pack::{Diagnostic, InstalledPack};
use std::path::PathBuf;
use toml::Value;

#[derive(Debug, Clone, PartialEq)]
pub(super) enum View {
    /// All the packs.
    Shelf,
    /// One pack.
    Pack,
    /// A group of numbers, by its place among them.
    Group(usize),
    Table(Table),
    Entry(Table, String),
    Check,
    Differences,
}

/// What Enter does on a row.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Act {
    None,
    PlayOriginal,
    Play,
    PlayBuilt(PathBuf),
    New,
    Copy,
    Own(PathBuf),
    Ready(&'static str),
    Open(View),
    Value(Place, Kind),
    /// Takes the entry of this screen out of the pack.
    TakeBack(Table, String),
}

#[derive(Debug, Clone)]
pub(super) struct Row {
    pub label: String,
    pub value: String,
    /// Beside the value: what the original has, or a mark.
    pub note: String,
    /// Shown while the row is chosen.
    pub about: String,
    pub wrong: Vec<String>,
    pub heading: bool,
    pub act: Act,
}

fn row(label: impl Into<String>, act: Act) -> Row {
    Row {
        label: label.into(),
        value: String::new(),
        note: String::new(),
        about: String::new(),
        wrong: Vec::new(),
        heading: false,
        act,
    }
}

fn heading(label: impl Into<String>) -> Row {
    let heading = true;
    Row {
        heading,
        ..row(label, Act::None)
    }
}

/// `value` as a field of `kind` shows it.
fn shown(value: Option<&Value>, kind: &Kind, locale: Locale) -> String {
    match (kind, value) {
        (Kind::Flag, _) => {
            let on = value == Some(&Value::Boolean(true));
            if on { "[x]" } else { "[ ]" }.into()
        }
        (_, None) => PackLine::NotSet.text(locale).into(),
        (Kind::Choice(_), Some(v)) => {
            let code = v.as_str().unwrap_or_default();
            format!("< {} >", words::value(code, locale))
        }
        (_, Some(v)) => written(v),
    }
}

/// `value` as it is typed.
pub(super) fn written(value: &Value) -> String {
    let text = value.as_str().map(String::from);
    text.unwrap_or_else(|| value.to_string())
}

/// What the screens are made from.
pub(super) struct Rows<'a> {
    pub shelf: Option<&'a Shelf>,
    pub built: &'a [InstalledPack],
    pub source: Option<&'a Source>,
    pub locale: Locale,
}

impl Rows<'_> {
    fn text(&self, line: PackLine) -> &'static str {
        line.text(self.locale)
    }

    pub fn of(&self, view: &View, query: &str) -> Vec<Row> {
        let of = |rows: fn(&Self, &Source) -> Vec<Row>| {
            let rows = self.source.map(|s| rows(self, s));
            rows.unwrap_or_default()
        };
        match view {
            View::Shelf => self.shelf(),
            View::Pack => of(Self::pack),
            View::Check => of(Self::check),
            View::Differences => of(Self::differences),
            View::Group(at) => self.source.map_or(vec![], |s| self.group(s, *at)),
            View::Table(table) => self.source.map_or(vec![], |s| self.table(s, *table, query)),
            View::Entry(table, name) => self.source.map_or(vec![], |s| self.entry(s, *table, name)),
        }
    }

    fn shelf(&self) -> Vec<Row> {
        let mut rows = vec![row(self.text(PackLine::PlayOriginal), Act::PlayOriginal)];
        rows.push(heading(self.text(PackLine::Own)));
        for dir in self.shelf.map(Shelf::own).unwrap_or_default() {
            rows.push(row(Shelf::name(&dir), Act::Own(dir)));
        }
        rows.push(row(self.text(PackLine::New), Act::New));
        rows.push(heading(self.text(PackLine::Ready)));
        for (id, files) in ready() {
            let source = files.0["pack.toml"].parse::<toml::Table>();
            let source = source.unwrap_or_default();
            let own = |key: &str| source.get(key).and_then(Value::as_str).unwrap_or_default();
            let (name, about) =
                words::ready(id, self.locale).unwrap_or_else(|| (own("name"), own("description")));
            let about = about.to_string();
            rows.push(Row {
                about,
                ..row(name, Act::Ready(id))
            });
        }
        if !self.built.is_empty() {
            rows.push(heading(self.text(PackLine::Installed)));
        }
        for pack in self.built {
            let label = format!("{} {}", pack.id, pack.version);
            rows.push(row(label, Act::PlayBuilt(pack.path.clone())));
        }
        rows
    }

    /// A row of the value at `place`.
    fn value(&self, source: &Source, label: String, place: Place, kind: Kind) -> Row {
        let own = source.own(&place);
        let original = Source::original(&place);
        let is = own.as_ref().or(original.as_ref());
        // a value of a new entry is nobody's but hers
        let changed = own.is_some() && own != original;
        let changed = changed && !matches!(&place, Place::Manifest(_) | Place::Name(_));
        let changed = changed && !self.is_new(source, &place);
        let note = match changed {
            true => {
                let was = shown(original.as_ref(), &kind, self.locale);
                Messages::pack_original(&was, self.locale)
            }
            false => String::new(),
        };
        let errors = source.report.errors.iter().filter(|d| stands(d, &place));
        Row {
            value: shown(is, &kind, self.locale),
            note,
            wrong: errors
                .map(|d| on_a_line(&said(&d.message, self.locale)))
                .collect(),
            ..row(label, Act::Value(place, kind))
        }
    }

    fn is_new(&self, source: &Source, place: &Place) -> bool {
        matches!(place, Place::Entry(table, name, _) if source.is_new(*table, name))
    }

    fn pack(&self, source: &Source) -> Vec<Row> {
        let mut rows = vec![row(self.text(PackLine::Play), Act::Play)];
        if source.dir.is_none() {
            rows.push(row(self.text(PackLine::CopyReady), Act::Copy));
        }
        let own = [
            (PackLine::Name, "name"),
            (PackLine::Version, "version"),
            (PackLine::About, "description"),
        ];
        for (label, key) in own {
            let label = self.text(label).to_string();
            let mut row = self.value(source, label, Place::Manifest(key), Kind::Text);
            match (key, source.ready_words(self.locale)) {
                ("name", Some((name, _))) => row.value = name.into(),
                ("description", Some((_, about))) => row.value = about.into(),
                _ => {}
            }
            rows.push(row);
        }
        let changed = |n: usize| match n {
            0 => String::new(),
            n => Messages::pack_changed(n, self.locale),
        };
        rows.push(heading(self.text(PackLine::Mechanics)));
        for (at, group) in groups().iter().enumerate() {
            let (title, about) = words::group(&group.name, &group.about, self.locale);
            rows.push(Row {
                value: changed(source.changed(&group.name)),
                about,
                ..row(title, Act::Open(View::Group(at)))
            });
        }
        rows.push(heading(self.text(PackLine::Entries)));
        for table in Table::ALL {
            rows.push(Row {
                value: changed(source.names(table).len()),
                ..row(
                    words::table(table.code(), self.locale),
                    Act::Open(View::Table(table)),
                )
            });
        }
        let (errors, warnings) = (source.report.errors.len(), source.report.warnings.len());
        rows.push(heading(""));
        rows.push(Row {
            value: Messages::pack_found(errors, warnings, self.locale),
            ..row(self.text(PackLine::Check), Act::Open(View::Check))
        });
        let label = self.text(PackLine::Differences);
        rows.push(row(label, Act::Open(View::Differences)));
        rows
    }

    fn group(&self, source: &Source, at: usize) -> Vec<Row> {
        let group = &groups()[at];
        let mut rows = Vec::new();
        for number in &group.numbers {
            let label = words::number(&group.name, &number.name, &number.about, self.locale);
            let place = |part| Place::Number(group.name.clone(), number.name.clone(), part);
            if number.parts.is_empty() {
                rows.push(self.value(source, label, place(None), number.kind.clone()));
                continue;
            }
            rows.push(heading(label));
            for part in &number.parts {
                let label = format!("  {}", words::field(&part.name, self.locale));
                let place = place(Some(part.name.clone()));
                rows.push(self.value(source, label, place, part.kind.clone()));
            }
        }
        rows
    }

    /// The entries that have `query` in a name; those the pack changes are the first.
    fn table(&self, source: &Source, table: Table, query: &str) -> Vec<Row> {
        let own = source.names(table);
        let rest = original(table).0.iter().filter(|n| !own.contains(n));
        let query = query.trim().to_lowercase();
        let found = |name: &str, said: &str| {
            let has = |text: &str| text.to_lowercase().contains(&query);
            query.is_empty() || has(name) || has(said)
        };
        let mut rows = Vec::new();
        for name in own.iter().chain(rest) {
            let label = self.entry_name(source, table, name);
            if !found(name, &label) {
                continue;
            }
            let mark = match () {
                () if !own.contains(name) => "",
                () if source.is_new(table, name) => self.text(PackLine::NewMark),
                () if source.is_removed(table, name) => self.text(PackLine::RemovedMark),
                () => self.text(PackLine::Changed),
            };
            let errors = source.report.errors.iter();
            let errors = errors.filter(|d| d.file == table.file() && d.entry == *name);
            rows.push(Row {
                value: if label == *name {
                    String::new()
                } else {
                    name.clone()
                },
                note: mark.into(),
                wrong: errors
                    .map(|d| on_a_line(&said(&d.message, self.locale)))
                    .collect(),
                ..row(label, Act::Open(View::Entry(table, name.clone())))
            });
        }
        rows
    }

    /// The name of an entry in the language of the game.
    pub fn entry_name(&self, source: &Source, table: Table, name: &str) -> String {
        let hers = source.own(&Place::Name(name.into()));
        let hers = hers.filter(|_| self.locale == Locale::Uk && source.is_new(table, name));
        let hers = hers.and_then(|v| v.as_str().map(String::from));
        hers.unwrap_or_else(|| words::entry(table, name, self.locale))
    }

    fn entry(&self, source: &Source, table: Table, name: &str) -> Vec<Row> {
        let new = source.is_new(table, name);
        let mut rows = Vec::new();
        let place = |key: &str| Place::Entry(table, name.into(), key.into());
        let fields = fields(table);
        let seen = |d: &Diagnostic| fields.iter().any(|f| stands(d, &place(&f.name)));
        let errors = source.report.errors.iter();
        let whole = errors.filter(|d| d.file == table.file() && d.entry == name && !seen(d));
        let wrong: Vec<String> = whole
            .map(|d| on_a_line(&said(&d.message, self.locale)))
            .collect();
        if new {
            let label = self.text(PackLine::UkrainianName).to_string();
            rows.push(self.value(source, label, Place::Name(name.into()), Kind::Text));
        }
        for field in &fields {
            // a new entry is taken out whole
            if new && field.name == "remove" {
                continue;
            }
            let label = words::field(&field.name, self.locale);
            rows.push(self.value(source, label, place(&field.name), field.kind.clone()));
        }
        if source.names(table).iter().any(|n| n == name) {
            let label = match new {
                true => PackLine::TakeOut,
                false => PackLine::TakeBack,
            };
            let act = Act::TakeBack(table, name.into());
            rows.push(row(self.text(label), act));
        }
        if let Some(first) = rows.first_mut() {
            first.wrong.splice(0..0, wrong);
        }
        rows
    }

    fn check(&self, source: &Source) -> Vec<Row> {
        let mut rows = Vec::new();
        let all = [&source.report.errors, &source.report.warnings];
        for (list, is_error) in all.into_iter().zip([true, false]) {
            for d in list {
                let field = d.field.iter().map(|f| format!(".{f}"));
                let at = format!("{}: {}{}", d.file, d.entry, field.collect::<String>());
                let text = on_a_line(&said(&d.message, self.locale));
                let mut said = heading(at.trim_end_matches(": "));
                match is_error {
                    true => said.wrong = vec![text],
                    false => said.about = text,
                }
                rows.push(said);
            }
        }
        if rows.is_empty() {
            rows.push(row(words::word("clean", self.locale), Act::None));
        }
        rows
    }

    /// The value of a diff: JSON, where a word needs no quotes.
    fn differing(&self, text: &str) -> String {
        match text {
            "<absent>" | "null" => self.text(PackLine::NotSet).into(),
            "true" => words::word("on", self.locale).into(),
            "false" => words::word("off", self.locale).into(),
            _ => {
                let word = serde_json::from_str::<String>(text);
                word.map_or_else(|_| text.into(), |w| words::value(&w, self.locale))
            }
        }
    }

    fn differences(&self, source: &Source) -> Vec<Row> {
        let mut rows = Vec::new();
        let mut under = (String::new(), String::new());
        let all = source.differences();
        for d in all.iter().filter(|d| d.table != "manifest") {
            let table = Table::ALL.into_iter().find(|t| t.code() == d.table);
            let entry = (d.table.clone(), d.entry.clone());
            if under != entry {
                let title = match table {
                    Some(table) => self.entry_name(source, table, &d.entry),
                    None => words::group(&d.entry, "", self.locale).0,
                };
                rows.push(heading(title));
                under = entry;
            }
            let label = match table {
                Some(_) => words::field(&d.field, self.locale),
                None => words::number(&d.entry, &d.field, &d.field, self.locale),
            };
            let (before, after) = (self.differing(&d.before), self.differing(&d.after));
            rows.push(row(format!("{label}: {before} → {after}"), Act::None));
        }
        if rows.is_empty() {
            rows.push(row(words::word("identical", self.locale), Act::None));
        }
        rows
    }
}

/// Whether `d` is about the value at `place`.
fn stands(d: &Diagnostic, place: &Place) -> bool {
    match place {
        Place::Manifest(key) => d.file == "pack.toml" && d.field.as_deref() == Some(key),
        Place::Number(group, number, part) => {
            let part = part.iter().map(|p| format!(".{p}")).collect::<String>();
            d.file == "mechanics.toml" && d.entry == format!("{group}.{number}{part}")
        }
        Place::Entry(table, name, key) => {
            d.file == table.file() && d.entry == *name && d.field.as_deref() == Some(key)
        }
        Place::Name(_) => false,
    }
}
