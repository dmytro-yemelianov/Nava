//! The sources of one pack as they are edited: what a row holds, and a change of it written in
//! the file with everything else of the file, its comments too, left as it was.

use super::document::{commented, drop_empty, put, take_out, List};
use super::fields::{entries, fields, groups, original, Table};
use super::twins::agree;
use nava_data::ruleset::Ruleset;
use nava_i18n::Locale;
use nava_pack::{
    build_from_files, check_files, diff, read_pack_files_from_dir, DiffEntry, PackFiles, Report,
};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use toml::Value;
use toml_edit::{DocumentMut, Item};

/// The Ukrainian names of what the pack adds.
const NAMES: &str = "i18n/uk.toml";

/// Where a value stands in the files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Place {
    /// A key of `pack.toml`.
    Manifest(&'static str),
    /// `group.number` and the part of the number.
    Number(String, String, Option<String>),
    /// A field of an entry.
    Entry(Table, String, String),
    /// The Ukrainian name of an entry that the pack adds.
    Name(String),
}

pub(super) struct Source {
    /// The folder of the files; `None` for a ready pack, which cannot be changed.
    pub dir: Option<PathBuf>,
    pub files: PackFiles,
    read: BTreeMap<String, toml::Table>,
    pub report: Report,
    before: Vec<PackFiles>,
}

/// A part left out is zero: `per_blessing` where there is no step.
fn same(a: &Value, b: &Value) -> bool {
    let (Value::Table(x), Value::Table(y)) = (a, b) else {
        return a == b;
    };
    let part = |t: &toml::Table, k: &str| t.get(k).cloned().unwrap_or(Value::Integer(0));
    x.keys().chain(y.keys()).all(|k| part(x, k) == part(y, k))
}

fn text(e: impl std::fmt::Display) -> String {
    e.to_string()
}

/// Writes a file whole or not at all, so that a full disk does not leave half of it.
pub(super) fn write_whole(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let path = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    std::fs::create_dir_all(path.parent().expect("a folder"))?;
    let beside = path.with_extension("tmp");
    let written = std::fs::write(&beside, bytes).and_then(|()| std::fs::rename(&beside, &path));
    if written.is_err() {
        let _ = std::fs::remove_file(&beside);
    }
    written
}

impl Source {
    pub fn new(dir: Option<PathBuf>, files: PackFiles) -> Source {
        let mut source = Source {
            dir,
            files,
            read: BTreeMap::new(),
            report: Report::default(),
            before: Vec::new(),
        };
        source.refresh();
        source
    }

    fn refresh(&mut self) {
        let read = |(file, text): (&String, &String)| Some((file.clone(), text.parse().ok()?));
        self.read = self.files.0.iter().filter_map(read).collect();
        self.report = check_files(&self.files);
    }

    /// Reads the files again when another program changed them; what was changed here before
    /// is not undone then, as that would take her text away.
    pub fn reload(&mut self) -> Result<(), String> {
        let Some(dir) = &self.dir else {
            return Ok(());
        };
        let there = read_pack_files_from_dir(dir).map_err(text)?;
        if there != self.files {
            self.files = there;
            self.before.clear();
            self.refresh();
        }
        Ok(())
    }

    fn file(&self, name: &str) -> Option<&toml::Table> {
        self.read.get(name)
    }

    pub fn manifest(&self, key: &str) -> Option<&str> {
        self.file("pack.toml")?.get(key)?.as_str()
    }

    /// The name and the description of a ready pack in the language of the game; the pack
    /// itself is the same in both, as a saved game names it by its hash.
    pub fn ready_words(&self, locale: Locale) -> Option<(&'static str, &'static str)> {
        let id = self.manifest("id").filter(|_| self.dir.is_none())?;
        super::words::ready(id, locale)
    }

    fn number(&self, group: &str, number: &str) -> Option<&Value> {
        self.file("mechanics.toml")?.get(group)?.get(number)
    }

    fn entry(&self, table: Table, name: &str) -> Option<&toml::Table> {
        let list = self.file(table.file())?.get(table.key())?.as_array()?;
        let named = |e: &&Value| e.get("name").and_then(Value::as_str) == Some(name);
        list.iter().find(named)?.as_table()
    }

    fn field(&self, table: Table, name: &str, key: &str) -> Option<&Value> {
        self.entry(table, name)?.get(key)
    }

    /// What the pack itself says at `place`.
    pub fn own(&self, place: &Place) -> Option<Value> {
        let own = match place {
            Place::Manifest(key) => self.file("pack.toml")?.get(*key),
            Place::Number(group, number, None) => self.number(group, number),
            Place::Number(group, number, Some(part)) => {
                let set = self.number(group, number)?;
                return Some(set.get(part).cloned().unwrap_or(Value::Integer(0)));
            }
            Place::Entry(table, name, key) => self.field(*table, name, key),
            Place::Name(name) => self.file(NAMES)?.get(name),
        };
        own.cloned()
    }

    /// What the original has there.
    pub fn original(place: &Place) -> Option<Value> {
        match place {
            Place::Manifest(_) | Place::Name(_) => None,
            Place::Number(group, number, part) => {
                let group = groups().iter().find(|g| g.name == *group)?;
                let of = group.numbers.iter().find(|n| n.name == *number)?;
                match part {
                    None => Some(of.original.clone()),
                    Some(part) => {
                        let set = of.original.get(part).cloned();
                        Some(set.unwrap_or(Value::Integer(0)))
                    }
                }
            }
            Place::Entry(table, name, key) => {
                let entry = original(*table).1.get(name)?;
                let removed = (key == "remove").then_some(Value::Boolean(false));
                entry.get(key).cloned().or(removed)
            }
        }
    }

    /// The names of the entries in the pack's file.
    pub fn names(&self, table: Table) -> Vec<String> {
        let file = self.file(table.file());
        file.map(|f| entries(f, table).0).unwrap_or_default()
    }

    pub fn is_new(&self, table: Table, name: &str) -> bool {
        self.field(table, name, "new") == Some(&Value::Boolean(true))
    }

    pub fn is_removed(&self, table: Table, name: &str) -> bool {
        self.field(table, name, "remove") == Some(&Value::Boolean(true))
    }

    /// How many numbers of `group` the pack changes.
    pub fn changed(&self, group: &str) -> usize {
        let file = self.file("mechanics.toml");
        let numbers = file.and_then(|f| f.get(group)?.as_table());
        let changes = |(number, value): &(&String, &Value)| {
            let place = Place::Number(group.into(), number.to_string(), None);
            !Self::original(&place).is_some_and(|o| same(value, &o))
        };
        numbers.map_or(0, |n| n.iter().filter(changes).count())
    }

    /// What the pack changes, once it can be built.
    pub fn differences(&self) -> Vec<DiffEntry> {
        let built = build_from_files(&self.files);
        built.map_or_else(
            |_| Vec::new(),
            |(pack, _)| diff(&Ruleset::vanilla(), &pack.ruleset),
        )
    }

    /// `change` made in the document of `file`, and kept in its folder.
    fn edit(
        &mut self,
        file: &str,
        change: impl FnOnce(&mut DocumentMut) -> Result<(), String>,
    ) -> Result<(), String> {
        let was = self.files.clone();
        let text_of = was.0.get(file).map_or("", String::as_str);
        let mut doc: DocumentMut = text_of.parse().map_err(text)?;
        change(&mut doc)?;
        let new = doc.to_string();
        match new.trim().is_empty() {
            true => self.files.0.remove(file),
            false => self.files.0.insert(file.to_string(), new),
        };
        self.keep(was)
    }

    /// Writes the files, `was` before them; a folder that cannot be written keeps `was`.
    fn keep(&mut self, was: PackFiles) -> Result<(), String> {
        if self.files == was {
            return Ok(());
        }
        if let Err(e) = self.write(&was) {
            self.files = was;
            return Err(text(e));
        }
        self.before.push(was);
        self.refresh();
        Ok(())
    }

    fn write(&self, was: &PackFiles) -> std::io::Result<()> {
        let Some(dir) = &self.dir else {
            return Ok(());
        };
        for (name, new) in &self.files.0 {
            if was.0.get(name) != Some(new) {
                write_whole(&dir.join(name), new.as_bytes())?;
            }
        }
        for gone in was.0.keys().filter(|k| !self.files.0.contains_key(*k)) {
            std::fs::remove_file(dir.join(gone))?;
        }
        Ok(())
    }

    /// Takes back the last change; false when there is none.
    pub fn undo(&mut self) -> Result<bool, String> {
        self.reload()?;
        let Some(before) = self.before.pop() else {
            return Ok(false);
        };
        let was = std::mem::replace(&mut self.files, before);
        if let Err(e) = self.write(&was) {
            self.before.push(std::mem::replace(&mut self.files, was));
            return Err(text(e));
        }
        self.refresh();
        Ok(true)
    }

    /// Sets `place`, or with `None` gives it back to the original. What the original has is
    /// not written.
    pub fn set(&mut self, place: &Place, value: Option<Value>) -> Result<(), String> {
        self.reload()?;
        let whole = match (place, value) {
            (Place::Number(group, number, Some(part)), value) => {
                return self.set_part(group, number, part, value);
            }
            (_, value) => value,
        };
        let is_original = |v: &Value| Self::original(place).is_some_and(|o| same(v, &o));
        let whole = whole.filter(|v| !is_original(v));
        match place {
            Place::Manifest(key) => self.edit("pack.toml", |doc| match &whole {
                Some(v) => put(doc.as_table_mut(), key, v),
                None => {
                    doc.remove(key);
                    Ok(())
                }
            }),
            Place::Name(name) => self.edit(NAMES, |doc| match &whole {
                Some(v) => put(doc.as_table_mut(), name, v),
                None => {
                    doc.remove(name);
                    Ok(())
                }
            }),
            Place::Number(group, number, _) => self.set_number(group, number, whole),
            Place::Entry(table, name, key) => self.set_field(*table, name, key, whole),
        }
    }

    fn set_part(
        &mut self,
        group: &str,
        number: &str,
        part: &str,
        value: Option<Value>,
    ) -> Result<(), String> {
        let whole = Place::Number(group.into(), number.into(), None);
        let place = Place::Number(group.into(), number.into(), Some(part.into()));
        let now = self.own(&whole).or_else(|| Self::original(&whole));
        let mut now = now.and_then(|v| v.as_table().cloned()).unwrap_or_default();
        let value = value.or_else(|| Self::original(&place));
        now.insert(part.into(), value.unwrap_or(Value::Integer(0)));
        self.set(&whole, Some(Value::Table(now)))
    }

    fn set_number(
        &mut self,
        group: &str,
        number: &str,
        value: Option<Value>,
    ) -> Result<(), String> {
        let original = Self::original(&Place::Number(group.into(), number.into(), None));
        self.edit("mechanics.toml", |doc| {
            if value.is_none() && !doc.contains_key(group) {
                return Ok(());
            }
            let made = || Item::Table(toml_edit::Table::new());
            let table = doc.entry(group).or_insert_with(made).as_table_like_mut();
            let table = table.ok_or_else(|| format!("`{group}`?"))?;
            match &value {
                Some(v) => put(table, number, v)?,
                None => take_out(table, number, original.as_ref())?,
            }
            let empty = table.is_empty();
            if empty && !commented(doc.as_table(), group) {
                doc.remove(group);
            }
            Ok(())
        })
    }

    fn set_field(
        &mut self,
        table: Table,
        name: &str,
        key: &str,
        value: Option<Value>,
    ) -> Result<(), String> {
        let was = self.entry(table, name).cloned().unwrap_or_default();
        let mut now = was.clone();
        match value {
            Some(v) => now.insert(key.into(), v),
            None => now.remove(key),
        };
        if table == Table::Monsters {
            agree(&mut now, key);
        }
        let keys = was
            .keys()
            .chain(now.keys().filter(|k| !was.contains_key(*k)));
        let changed: Vec<&String> = keys.filter(|k| was.get(*k) != now.get(*k)).collect();
        if changed.is_empty() {
            return Ok(());
        }
        self.edit(table.file(), |doc| {
            let mut list = List::of(doc, table)?;
            let at = match list.index(name) {
                Some(at) => at,
                None => {
                    let mut entry = toml_edit::Table::new();
                    put(&mut entry, "name", &Value::String(name.into()))?;
                    list.push(entry);
                    list.index(name).expect("it was put there")
                }
            };
            let entry = list.entry(at).expect("the entry");
            for key in changed {
                let place = Place::Entry(table, name.into(), key.clone());
                match now.get(key) {
                    Some(v) => put(entry, key, v)?,
                    None => take_out(entry, key, Self::original(&place).as_ref())?,
                }
            }
            if list.says_nothing(at) {
                list.remove(at);
            }
            drop_empty(doc, table)
        })
    }

    /// Adds an entry `name` with all that `like` has in this pack.
    pub fn add(&mut self, table: Table, name: &str, like: &str) -> Result<(), String> {
        self.reload()?;
        let known = |key: &str| fields(table).iter().any(|f| f.name == key);
        let mut copied = original(table).1.get(like).cloned().unwrap_or_default();
        let own = self.entry(table, like).cloned().unwrap_or_default();
        for (key, value) in own.into_iter().filter(|(k, _)| known(k)) {
            copied.insert(key.clone(), value);
            if table == Table::Monsters {
                agree(&mut copied, &key);
            }
        }
        copied.retain(|key, _| known(key) && key != "remove");
        self.edit(table.file(), |doc| {
            let mut entry = toml_edit::Table::new();
            put(&mut entry, "name", &Value::String(name.into()))?;
            put(&mut entry, "new", &Value::Boolean(true))?;
            for field in fields(table) {
                if let Some(value) = copied.get(&field.name) {
                    put(&mut entry, &field.name, value)?;
                }
            }
            List::of(doc, table)?.push(entry);
            Ok(())
        })
    }

    /// Takes the entry `name` out of the pack: a new one is gone, the original's is as it was.
    pub fn drop_entry(&mut self, table: Table, name: &str) -> Result<(), String> {
        self.reload()?;
        self.edit(table.file(), |doc| {
            let mut list = List::of(doc, table)?;
            if let Some(at) = list.index(name) {
                list.remove(at);
            }
            drop_empty(doc, table)
        })?;
        if self.own(&Place::Name(name.into())).is_some() {
            self.set(&Place::Name(name.into()), None)?;
            // one change of hers
            self.before.pop();
        }
        Ok(())
    }
}
